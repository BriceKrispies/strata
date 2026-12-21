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
use nmkp_strata_kernel_intent::*;
use nmkp_strata_kernel_json::*;
use nmkp_strata_kernel_limits::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_4d2b4fbd {
C0,
C1(Tstrata_kernel_query_plan_QueryPlan),
}
#[derive(Clone)]
pub struct Tstd_Option_4d2b4fbd { pub v: Arc<__nm_Tstd_Option_4d2b4fbd> }

impl Tstd_Option_4d2b4fbd {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c89ca33b24182fe79() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_51a4190c {
C0,
C1(Tstd_Tuple2_059acdc9),
}
#[derive(Clone)]
pub struct Tstd_Option_51a4190c { pub v: Arc<__nm_Tstd_Option_51a4190c> }

impl Tstd_Option_51a4190c {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_ca05056f23871c564() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_6916384a {
C0,
C1(Tstrata_kernel_query_plan_FilterAccess),
}
#[derive(Clone)]
pub struct Tstd_Option_6916384a { pub v: Arc<__nm_Tstd_Option_6916384a> }

impl Tstd_Option_6916384a {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c52335b5669129a32() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_cd91190e {
C0,
C1(Tstrata_kernel_query_plan_IndexPlan),
}
#[derive(Clone)]
pub struct Tstd_Option_cd91190e { pub v: Arc<__nm_Tstd_Option_cd91190e> }

impl Tstd_Option_cd91190e {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c9d373b63f6c42c90() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_d8ae6517 {
C0,
C1(Tstrata_kernel_query_plan_Probe),
}
#[derive(Clone)]
pub struct Tstd_Option_d8ae6517 { pub v: Arc<__nm_Tstd_Option_d8ae6517> }

impl Tstd_Option_d8ae6517 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c81b90d32d0bbff26() }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_e957be88 {
C0,
C1(Tstrata_kernel_query_plan_Operand),
}
#[derive(Clone)]
pub struct Tstd_Option_e957be88 { pub v: Arc<__nm_Tstd_Option_e957be88> }

impl Tstd_Option_e957be88 {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_cf22da2df691ccc87() }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_059acdc9 {
pub f_0: Arc<String>,
pub f_1: Tstrata_kernel_query_plan_Atom,
}

impl Tstd_Tuple2_059acdc9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_059acdc9 { f_0: Arc::new(String::new()), f_1: Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_1aab4c24 {
pub f_0: Tstd_Option_4d2b4fbd,
pub f_1: Tstd_Option_ac72a09a,
}

impl Tstd_Tuple2_1aab4c24 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_1aab4c24 { f_0: Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) }, f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3e60253a {
pub f_0: Tstrata_types_CmpOp,
pub f_1: Tstrata_kernel_query_plan_Operand,
}

impl Tstd_Tuple2_3e60253a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3e60253a { f_0: Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) }, f_1: Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_e4792496 {
pub f_0: Tstd_Option_cd91190e,
pub f_1: Tstd_Option_ac72a09a,
}

impl Tstd_Tuple2_e4792496 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e4792496 { f_0: Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) }, f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Atom {
C0(Tstrata_kernel_query_plan_Operand),
C1(Tstrata_kernel_query_plan_Probe),
C2(Tstrata_types_CmpOp, Tstrata_kernel_query_plan_Operand),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Atom { pub v: Arc<__nm_Tstrata_kernel_query_plan_Atom> }

impl Tstrata_kernel_query_plan_Atom {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_FilterAccess {
C0,
C1,
C2(Tstrata_types_FieldId, Arc<Vec<Tstrata_types_Value>>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_FilterAccess { pub v: Arc<__nm_Tstrata_kernel_query_plan_FilterAccess> }

impl Tstrata_kernel_query_plan_FilterAccess {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c7d1774057dc9d0a6() }
}

#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_IndexPlan {
pub f_0: Tstrata_types_FieldId,
pub f_1: Tstrata_kernel_query_plan_Probe,
pub f_2: Tstrata_kernel_query_plan_PlanOrder,
}

impl Tstrata_kernel_query_plan_IndexPlan {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Operand {
C0(Tstrata_types_Value),
C1(Arc<String>),
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Operand { pub v: Arc<__nm_Tstrata_kernel_query_plan_Operand> }

impl Tstrata_kernel_query_plan_Operand {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_PlanOrder {
C0,
C1(u8),
C2(Arc<String>, u8),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_PlanOrder { pub v: Arc<__nm_Tstrata_kernel_query_plan_PlanOrder> }

impl Tstrata_kernel_query_plan_PlanOrder {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_ce452cf717c83a965() }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Probe {
C0(Tstrata_kernel_query_plan_Operand),
C1(Arc<Vec<Tstrata_types_Value>>),
C2(Arc<String>),
C3(Arc<Vec<Tstd_Tuple2_3e60253a>>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_Probe { pub v: Arc<__nm_Tstrata_kernel_query_plan_Probe> }

impl Tstrata_kernel_query_plan_Probe {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_QueryPlan {
C0,
C1(Tstrata_kernel_query_plan_IndexPlan),
C2(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_kernel_query_plan_QueryPlan { pub v: Arc<__nm_Tstrata_kernel_query_plan_QueryPlan> }

impl Tstrata_kernel_query_plan_QueryPlan {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c5581865b997b95ce() }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e38d6b4c {
C0(Tstrata_kernel_query_plan_QueryPlan),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e38d6b4c { pub v: Arc<__nm_Tstrata_types_Result_e38d6b4c> }

impl Tstrata_types_Result_e38d6b4c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e4ffcd7d {
C0(Tstrata_kernel_query_plan_IndexPlan),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e4ffcd7d { pub v: Arc<__nm_Tstrata_types_Result_e4ffcd7d> }

impl Tstrata_types_Result_e4ffcd7d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } })) } }
}

pub fn k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(mut a0: u8) -> Big {
return Big::S(240i64);
}

pub fn k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(mut a0: u8) -> Big {
return Big::S(16i64);
}

pub fn k_strata_kernel_query_plan_QueryPlan_is_sc_086c9319(mut a0: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
let mut r_2: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_2 = 1u8;
}
_ => {
r_2 = 0u8;
}
}
}
return r_2;
}

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_51a4190c {
let mut r_155: Tstd_Option_51a4190c;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_11: Tstrata_types_CmpOp;
let mut v_12: Tstrata_types_Expr;
let mut v_13: Tstrata_types_Expr;
let mut x_14: Tstd_Option_ac72a09a;
let mut x_15: Tstd_Option_ac72a09a;
let mut r_51: Tstd_Option_51a4190c;
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
x_14 = k_strata_kernel_query_plan_field_of_55b3a04b(v_12.clone());
x_15 = k_strata_kernel_query_plan_field_of_55b3a04b(v_13.clone());
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_32: Tstd_Option_51a4190c;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = __nm_ca05056f23871c564();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Tstd_Option_e957be88;
let mut r_31: Tstd_Option_51a4190c;
v_16 = __f0;
t_17 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_12, a1);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
r_31 = __nm_ca05056f23871c564();
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
let mut v_18: Tstrata_kernel_query_plan_Operand;
let mut x_19: Tstrata_types_CmpOp;
let mut r_30: Tstd_Option_51a4190c;
v_18 = __f0;
x_19 = k_strata_kernel_query_plan_flip_d1a56db3(v_11);
{ let __nm_s = x_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_20: Tstrata_kernel_query_plan_Atom;
let mut t_21: Tstd_Tuple2_059acdc9;
t_20 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_18)) };
t_21 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_20 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_21)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_30 = __nm_ca05056f23871c564();
}
_ => {
let mut t_22: Tstrata_kernel_query_plan_Atom;
let mut t_23: Tstd_Tuple2_059acdc9;
t_22 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_23 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_22 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_23)) };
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
r_32 = r_31;
}
_ => {
__nm_trap();
}
}
}
r_51 = r_32;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_33: Arc<String>;
let mut r_50: Tstd_Option_51a4190c;
v_33 = __f0;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_34: Tstd_Option_e957be88;
let mut r_48: Tstd_Option_51a4190c;
t_34 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_13, a1);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
r_48 = __nm_ca05056f23871c564();
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
let mut v_35: Tstrata_kernel_query_plan_Operand;
let mut x_36: Tstrata_types_CmpOp;
let mut r_47: Tstd_Option_51a4190c;
v_35 = __f0;
x_36 = v_11;
{ let __nm_s = x_36.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
let mut t_37: Tstrata_kernel_query_plan_Atom;
let mut t_38: Tstd_Tuple2_059acdc9;
t_37 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_35)) };
t_38 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_37 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_38)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_47 = __nm_ca05056f23871c564();
}
_ => {
let mut t_39: Tstrata_kernel_query_plan_Atom;
let mut t_40: Tstd_Tuple2_059acdc9;
t_39 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_40 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_39 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_40)) };
}
}
}
r_48 = r_47;
}
_ => {
__nm_trap();
}
}
}
r_50 = r_48;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_50 = __nm_ca05056f23871c564();
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
r_155 = r_51;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_52: Tstrata_types_Expr;
let mut v_53: Tstrata_types_Expr;
let mut x_54: Tstd_Option_ac72a09a;
let mut r_127: Tstd_Option_51a4190c;
v_52 = __f0;
v_53 = __f1;
x_54 = k_strata_kernel_query_plan_field_of_55b3a04b(v_52);
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_127 = __nm_ca05056f23871c564();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_55: Arc<String>;
let mut r_126: Tstd_Option_51a4190c;
v_55 = __f0;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_56: Tstrata_types_Value;
let mut r_77: Tstd_Option_51a4190c;
v_56 = __f0;
{ let __nm_s = v_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_62: Arc<Vec<Tstrata_types_Value>>;
let mut t_71: Arc<dyn Fn(Tstrata_types_Value) -> u8>;
let mut x_72: u8;
let mut r_76: Tstd_Option_51a4190c;
v_62 = __f0;
t_71 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_72 = k_std_array_all_5c74c297_u(t_71, v_62.clone());
if (x_72) != 0 {
let mut t_73: Tstrata_kernel_query_plan_Probe;
let mut t_74: Tstrata_kernel_query_plan_Atom;
let mut t_75: Tstd_Tuple2_059acdc9;
t_73 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C1(v_62)) };
t_74 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_73)) };
t_75 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_74 };
r_76 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_75)) };
} else {
r_76 = __nm_ca05056f23871c564();
}
r_77 = r_76;
}
_ => {
r_77 = __nm_ca05056f23871c564();
}
}
}
r_126 = r_77;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_83: Arc<String>;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: u8;
let mut r_89: Tstd_Option_51a4190c;
v_83 = __f0;
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = k_std_set_has_d3ea80de_u(t_84, a1.f_3, v_83.clone());
if (t_85) != 0 {
let mut t_86: Tstrata_kernel_query_plan_Probe;
let mut t_87: Tstrata_kernel_query_plan_Atom;
let mut t_88: Tstd_Tuple2_059acdc9;
t_86 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C2(v_83)) };
t_87 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_86)) };
t_88 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_87 };
r_89 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_88)) };
} else {
r_89 = __nm_ca05056f23871c564();
}
r_126 = r_89;
}
_ => {
r_126 = __nm_ca05056f23871c564();
}
}
}
r_127 = r_126;
}
_ => {
__nm_trap();
}
}
}
r_155 = r_127;
}
_ => {
r_155 = __nm_ca05056f23871c564();
}
}
}
return r_155;
}

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(mut a0: Tstrata_types_Value) -> u8 {
let mut r_70: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
r_70 = 0u8;
}
_ => {
r_70 = 1u8;
}
}
}
return r_70;
}

pub fn k_strata_kernel_query_plan_conjuncts_99d2e686_u(mut a0: Tstrata_types_Expr, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<Vec<Tstrata_types_Expr>> {
let mut r_74: Arc<Vec<Tstrata_types_Expr>>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut t_1: Tstrata_types_Expr;
v_0 = __f0;
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(v_0)) };
r_74 = { let mut __t = a1; let __v = t_1; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Tstrata_types_Scope;
let mut v_3: Arc<String>;
let mut t_4: Tstrata_types_Expr;
v_2 = __f0;
v_3 = __f1;
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_74 = { let mut __t = a1; let __v = t_4; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_5: Tstrata_types_Scope;
let mut v_6: Arc<String>;
let mut v_7: Arc<String>;
let mut t_8: Tstrata_types_Expr;
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_5, v_6, v_7)) };
r_74 = { let mut __t = a1; let __v = t_8; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Tstrata_types_Expr;
v_9 = __f0;
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_9)) };
r_74 = { let mut __t = a1; let __v = t_10; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C4 => {
let mut t_11: Tstrata_types_Expr;
t_11 = __nm_cd73a0f4de3d891cc();
r_74 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C5 => {
let mut t_12: Tstrata_types_Expr;
t_12 = __nm_c8980303cc5222626();
r_74 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
let mut v_13: Tstrata_types_RoleId;
let mut t_14: Tstrata_types_Expr;
v_13 = __f0;
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_13)) };
r_74 = { let mut __t = a1; let __v = t_14; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_15: Tstrata_types_Expr;
let mut t_16: Tstrata_types_Expr;
v_15 = __f0;
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_15)) };
r_74 = { let mut __t = a1; let __v = t_16; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_17: Arc<Vec<Tstrata_types_Expr>>;
let mut t_18: Arc<Vec<Tstrata_types_Expr>>;
let mut t_20: u64;
let mut t_21: u64;
v_17 = __f0;
t_18 = a1;
t_20 = 0u64;
t_21 = (v_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.query_plan.conjuncts");
let mut t_19: Tstrata_types_Expr;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = v_17[__nm_ix(t_20)].clone();
t_18 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(t_19, t_18);
t_20 = (t_20).wrapping_add(1u64);
}
r_74 = t_18;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_23: Arc<Vec<Tstrata_types_Expr>>;
let mut t_24: Tstrata_types_Expr;
v_23 = __f0;
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_23)) };
r_74 = { let mut __t = a1; let __v = t_24; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_25: Tstrata_types_CmpOp;
let mut v_26: Tstrata_types_Expr;
let mut v_27: Tstrata_types_Expr;
let mut t_28: Tstrata_types_Expr;
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
t_28 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_25, v_26, v_27)) };
r_74 = { let mut __t = a1; let __v = t_28; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_29: Tstrata_types_Expr;
let mut v_30: Tstrata_types_Expr;
let mut t_31: Tstrata_types_Expr;
v_29 = __f0;
v_30 = __f1;
t_31 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_29, v_30)) };
r_74 = { let mut __t = a1; let __v = t_31; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_32: Tstrata_types_Expr;
let mut t_33: Tstrata_types_Expr;
v_32 = __f0;
t_33 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_32)) };
r_74 = { let mut __t = a1; let __v = t_33; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_34: Tstrata_types_Expr;
let mut t_35: Tstrata_types_Expr;
v_34 = __f0;
t_35 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_34)) };
r_74 = { let mut __t = a1; let __v = t_35; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_36: Tstrata_types_Expr;
let mut t_37: Tstrata_types_Expr;
v_36 = __f0;
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_36)) };
r_74 = { let mut __t = a1; let __v = t_37; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_38: Tstrata_types_Expr;
let mut v_39: Tstrata_types_Expr;
let mut t_40: Tstrata_types_Expr;
v_38 = __f0;
v_39 = __f1;
t_40 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_38, v_39)) };
r_74 = { let mut __t = a1; let __v = t_40; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_41: Tstrata_types_Expr;
let mut v_42: Tstrata_types_Expr;
let mut t_43: Tstrata_types_Expr;
v_41 = __f0;
v_42 = __f1;
t_43 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_41, v_42)) };
r_74 = { let mut __t = a1; let __v = t_43; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_44: Tstrata_types_Expr;
let mut t_45: Tstrata_types_Expr;
v_44 = __f0;
t_45 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_44)) };
r_74 = { let mut __t = a1; let __v = t_45; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_46: Tstrata_types_Expr;
let mut t_47: Tstrata_types_Expr;
v_46 = __f0;
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_46)) };
r_74 = { let mut __t = a1; let __v = t_47; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_48: Tstrata_types_Expr;
let mut t_49: Tstrata_types_Expr;
v_48 = __f0;
t_49 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_48)) };
r_74 = { let mut __t = a1; let __v = t_49; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_50: Tstrata_types_Expr;
let mut v_51: Tstrata_types_Expr;
let mut v_52: Tstrata_types_Expr;
let mut v_53: Tstrata_types_Expr;
let mut t_54: Tstrata_types_Expr;
v_50 = __f0;
v_51 = __f1;
v_52 = __f2;
v_53 = __f3;
t_54 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_50, v_51, v_52, v_53)) };
r_74 = { let mut __t = a1; let __v = t_54; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_55: Tstrata_types_Expr;
let mut v_56: Tstrata_types_Expr;
let mut v_57: Tstrata_types_Expr;
let mut t_58: Tstrata_types_Expr;
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_55, v_56, v_57)) };
r_74 = { let mut __t = a1; let __v = t_58; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_59: Tstrata_types_ArithOp;
let mut v_60: Tstrata_types_Expr;
let mut v_61: Tstrata_types_Expr;
let mut t_62: Tstrata_types_Expr;
v_59 = __f0;
v_60 = __f1;
v_61 = __f2;
t_62 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_59, v_60, v_61)) };
r_74 = { let mut __t = a1; let __v = t_62; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_63: Tstrata_types_Expr;
let mut v_64: Tstrata_types_Expr;
let mut t_65: Tstrata_types_Expr;
v_63 = __f0;
v_64 = __f1;
t_65 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_63, v_64)) };
r_74 = { let mut __t = a1; let __v = t_65; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_66: Tstrata_types_DurationUnit;
let mut v_67: Tstrata_types_Expr;
let mut t_68: Tstrata_types_Expr;
v_66 = __f0;
v_67 = __f1;
t_68 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_66, v_67)) };
r_74 = { let mut __t = a1; let __v = t_68; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_69: Tstrata_types_Expr;
let mut v_70: Tstrata_types_Expr;
let mut t_71: Tstrata_types_Expr;
v_69 = __f0;
v_70 = __f1;
t_71 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_69, v_70)) };
r_74 = { let mut __t = a1; let __v = t_71; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_72: Tstrata_types_Expr;
let mut t_73: Tstrata_types_Expr;
v_72 = __f0;
t_73 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C26(v_72)) };
r_74 = { let mut __t = a1; let __v = t_73; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_74;
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4(mut a0: Tstrata_kernel_query_plan_QueryPlan) -> Arc<String> {
let mut r_12: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_12 = __nm_tebbfb4da171f9805();
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
let mut v_0: Tstrata_kernel_query_plan_IndexPlan;
let mut r_10: Arc<String>;
v_0 = __f0;
{ let __nm_s = v_0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
let mut v_4: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
v_4 = __f0;
t_6 = v_0.f_0.f_0;
t_7 = __nm_cat(v_4, &*{")"});
t_8 = __nm_cat(__nm_t5903b5e6bc15b8ed(), &*{t_7});
t_9 = __nm_cat(t_6, &*{t_8});
r_10 = __nm_cat(__nm_t9da0d72fcbfcf519(), &*{t_9});
}
_ => {
let mut t_1: Arc<String>;
t_1 = v_0.f_0.f_0;
r_10 = __nm_cat(__nm_t10b3212b4a8b8e4b(), &*{t_1});
}
}
}
r_12 = r_10;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_12 = __nm_t3ac51cf7309f356e();
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_query_plan_field_of_55b3a04b(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut r_43: Tstd_Option_ac72a09a;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_2: Arc<String>;
v_2 = __f1;
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
_ => {
r_43 = __nm_ce976b50b3a22bcf2();
}
}
}
return r_43;
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_FilterAccess {
let mut r_219: Tstrata_kernel_query_plan_FilterAccess;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_219 = __nm_c7d1774057dc9d0a6();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
v_0 = __f0.clone();
r_219 = k_strata_kernel_query_plan_filter_access_441a7a56_u_o0(a0, a1, v_0, a2, a3);
}
_ => {
__nm_trap();
}
}
}
return r_219;
}

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66__nm_init() -> Arc<Vec<Tstd_Tuple2_059acdc9>> {
return Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66, k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66__nm_init)) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612__nm_init() -> Tstd_Option_6916384a {
let mut t_0: Tstrata_kernel_query_plan_FilterAccess;
t_0 = __nm_c07b762fdbf955e21();
return Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612() -> Tstd_Option_6916384a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612, k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612__nm_init)) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
return Arc::new(Vec::<Tstrata_types_Value>::new());
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596() -> Arc<Vec<Tstrata_types_Value>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596, k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596__nm_init)) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720() -> Arc<Vec<Tstrata_types_Expr>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720, k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720__nm_init)) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86__nm_init() -> Tstd_Option_6916384a {
let mut t_0: Tstrata_kernel_query_plan_FilterAccess;
t_0 = __nm_c7d1774057dc9d0a6();
return Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86() -> Tstd_Option_6916384a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86, k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86__nm_init)) }

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_o0(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut v_0: Tstrata_types_Expr, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_FilterAccess {
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_c840c1c2;
let mut r_218: Tstrata_kernel_query_plan_FilterAccess;
let mut r_219: Tstrata_kernel_query_plan_FilterAccess;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_72d7be2b_u(t_1, a0.f_1, a1.f_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_218 = __nm_c7d1774057dc9d0a6();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_3: Tstrata_types_ObjectTypeDef;
v_3 = __f0;
r_218 = k_strata_kernel_query_plan_filter_access_441a7a56_u_o1(v_0, a1, v_3, a2, a3);
}
_ => {
__nm_trap();
}
}
}
r_219 = r_218;
return r_219;
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_o1(mut v_0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef, mut v_3: Tstrata_types_ObjectTypeDef, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_FilterAccess {
let mut t_4: Arc<Vec<Tstrata_types_Expr>>;
let mut t_5: Arc<Vec<Tstrata_types_Expr>>;
let mut t_6: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_7: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_9: u64;
let mut t_10: u64;
let mut x_15: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_16: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_17: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_19: u64;
let mut t_20: u64;
let mut x_27: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_28: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_29: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_31: u64;
let mut t_32: u64;
let mut t_39: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_41: u64;
let mut t_42: u64;
let mut x_49: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_50: Tstd_Option_6916384a;
let mut t_51: Tstd_Option_6916384a;
let mut t_53: u64;
let mut t_54: u64;
let mut r_217: Tstrata_kernel_query_plan_FilterAccess;
let mut r_218: Tstrata_kernel_query_plan_FilterAccess;
t_4 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720();
t_5 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_0, t_4);
t_6 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_8: Tstrata_types_Expr;
let mut t_12: Tstd_Option_51a4190c;
let mut r_14: Arc<Vec<Tstd_Tuple2_059acdc9>>;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_8, a1.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_14 = t_7;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
let mut v_13: Tstd_Tuple2_059acdc9;
v_13 = __f0;
r_14 = { let mut __t = t_7; let __v = v_13; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_14;
t_9 = (t_9).wrapping_add(1u64);
}
x_15 = t_7;
t_16 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66();
t_17 = t_16;
t_19 = 0u64;
t_20 = (x_15.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_18: Tstd_Tuple2_059acdc9;
let mut r_26: Arc<Vec<Tstd_Tuple2_059acdc9>>;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_15[__nm_ix(t_19)].clone();
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
r_26 = { let mut __t = t_17; let __v = t_18; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
_ => {
r_26 = t_17;
}
}
}
t_17 = r_26;
t_19 = (t_19).wrapping_add(1u64);
}
x_27 = t_17;
t_28 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66();
t_29 = t_28;
t_31 = 0u64;
t_32 = (x_15.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_30: Tstd_Tuple2_059acdc9;
let mut r_38: Arc<Vec<Tstd_Tuple2_059acdc9>>;
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = x_15[__nm_ix(t_31)].clone();
{ let __nm_s = t_30.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
r_38 = { let mut __t = t_29; let __v = t_30; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
_ => {
r_38 = t_29;
}
}
}
t_29 = r_38;
t_31 = (t_31).wrapping_add(1u64);
}
t_39 = t_29;
t_41 = 0u64;
t_42 = (x_15.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_40: Tstd_Tuple2_059acdc9;
let mut r_48: Arc<Vec<Tstd_Tuple2_059acdc9>>;
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = x_15[__nm_ix(t_41)].clone();
{ let __nm_s = t_40.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
r_48 = { let mut __t = t_39; let __v = t_40; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
_ => {
r_48 = t_39;
}
}
}
t_39 = r_48;
t_41 = (t_41).wrapping_add(1u64);
}
x_49 = t_39;
t_50 = __nm_c52335b5669129a32();
t_51 = t_50;
t_53 = 0u64;
t_54 = (x_49.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_52: Tstd_Tuple2_059acdc9;
let mut r_215: Tstd_Option_6916384a;
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = x_49[__nm_ix(t_53)].clone();
{ let __nm_s = t_51.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6916384a::C0 => {
r_215 = k_strata_kernel_query_plan_filter_access_441a7a56_u_o2(v_3.clone(), t_52, a2.clone(), a3.clone());
}
__nm_Tstd_Option_6916384a::C1(__f0) => {
r_215 = t_51;
}
_ => {
__nm_trap();
}
}
}
t_51 = r_215;
t_53 = (t_53).wrapping_add(1u64);
}
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6916384a::C0 => {
r_217 = __nm_c7d1774057dc9d0a6();
}
__nm_Tstd_Option_6916384a::C1(__f0) => {
let mut v_216: Tstrata_kernel_query_plan_FilterAccess;
v_216 = __f0;
r_217 = v_216;
}
_ => {
__nm_trap();
}
}
}
r_218 = r_217;
return r_218;
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_o2(mut v_3: Tstrata_types_ObjectTypeDef, mut t_52: Tstd_Tuple2_059acdc9, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_661ee55f) -> Tstd_Option_6916384a {
let mut t_56: Tstrata_types_Result_567d44e7;
let mut r_213: Tstd_Option_6916384a;
let mut r_215: Tstd_Option_6916384a;
t_56 = k_strata_kernel_query_plan_indexable_e8945287_u(v_3, t_52.f_0.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_57: Tstd_Tuple2_0a298ea2;
v_57 = __f0;
r_213 = k_strata_kernel_query_plan_filter_access_441a7a56_u_o3(t_52, a2, a3, v_57);
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
r_213 = __nm_c52335b5669129a32();
}
_ => {
__nm_trap();
}
}
}
r_215 = r_213;
return r_215;
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_o3(mut t_52: Tstd_Tuple2_059acdc9, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_661ee55f, mut v_57: Tstd_Tuple2_0a298ea2) -> Tstd_Option_6916384a {
let mut r_211: Tstd_Option_6916384a;
let mut r_213: Tstd_Option_6916384a;
{ let __nm_s = t_52.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_58: Tstrata_kernel_query_plan_Operand;
v_58 = __f0;
r_211 = k_strata_kernel_query_plan_filter_access_441a7a56_u_o4(v_58, a2, a3, v_57);
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_106: Tstrata_kernel_query_plan_Probe;
v_106 = __f0;
r_211 = k_strata_kernel_query_plan_filter_access_441a7a56_u_o5(v_106, v_57, a2);
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
r_211 = __nm_c52335b5669129a32();
}
_ => {
__nm_trap();
}
}
}
r_213 = r_211;
return r_213;
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_o4(mut v_58: Tstrata_kernel_query_plan_Operand, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_661ee55f, mut v_57: Tstd_Tuple2_0a298ea2) -> Tstd_Option_6916384a {
let mut t_59: Tstd_Option_c822ccc5;
let mut r_105: Tstd_Option_6916384a;
let mut r_211: Tstd_Option_6916384a;
t_59 = k_strata_kernel_query_plan_operand_value_8b39809b_u(v_58, a2, a3);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_105 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_60: Tstrata_types_Value;
let mut t_61: Arc<Vec<Tstrata_types_Value>>;
let mut x_62: Arc<Vec<Tstrata_types_Value>>;
let mut t_63: u8;
let mut t_65: u64;
let mut t_66: u64;
let mut x_81: u8;
let mut r_104: Tstd_Option_6916384a;
v_60 = __f0;
t_61 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
x_62 = { let mut __t = t_61; let __v = v_60; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
t_63 = 0u8;
t_65 = 0u64;
t_66 = (x_62.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_64: Tstrata_types_Value;
let mut r_80: u8;
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = x_62[__nm_ix(t_65)].clone();
if (t_63) != 0 {
r_80 = 1u8;
} else {
let mut r_79: u8;
{ let __nm_s = t_64.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_79 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_79 = 1u8;
}
_ => {
let mut t_69: u8;
t_69 = k_strata_kernel_query_plan_keyable_0352fa7a(t_64);
r_79 = ((t_69) ^ (1u8));
}
}
}
r_80 = r_79;
}
t_63 = r_80;
t_65 = (t_65).wrapping_add(1u64);
}
x_81 = t_63;
if (x_81) != 0 {
r_104 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86();
} else {
let mut t_82: Arc<Vec<Tstrata_types_Value>>;
let mut t_83: Arc<Vec<Tstrata_types_Value>>;
let mut t_85: u64;
let mut t_86: u64;
let mut x_95: Arc<Vec<Tstrata_types_Value>>;
let mut t_96: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut x_97: Tstd_Set_254f2e53;
let mut t_98: Big;
let mut t_99: Big;
let mut t_100: u8;
let mut r_103: Tstd_Option_6916384a;
t_82 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
t_83 = t_82;
t_85 = 0u64;
t_86 = (x_62.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_84: Tstrata_types_Value;
let mut r_94: Arc<Vec<Tstrata_types_Value>>;
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
t_84 = x_62[__nm_ix(t_85)].clone();
{ let __nm_s = t_84.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_94 = t_83;
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_94 = t_83;
}
_ => {
r_94 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
}
}
t_83 = r_94;
t_85 = (t_85).wrapping_add(1u64);
}
x_95 = t_83;
t_96 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_97 = k_std_set_of_array_d383da05_u(t_96, x_95);
t_98 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_99 = k_std_set_size_94ca06e5(x_97.clone());
t_100 = __nm_blt(t_98, t_99);
if (t_100) != 0 {
r_103 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86();
} else {
let mut t_101: Arc<Vec<Tstrata_types_Value>>;
let mut t_102: Tstrata_kernel_query_plan_FilterAccess;
t_101 = k_std_set_elements_3363022d(x_97);
t_102 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(v_57.f_0, t_101)) };
r_103 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_102)) };
}
r_104 = r_103;
}
r_105 = r_104;
}
_ => {
__nm_trap();
}
}
}
r_211 = r_105;
return r_211;
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_o5(mut v_106: Tstrata_kernel_query_plan_Probe, mut v_57: Tstd_Tuple2_0a298ea2, mut a2: Tstd_Map_7ba94ddd) -> Tstd_Option_6916384a {
let mut r_208: Tstd_Option_6916384a;
let mut r_211: Tstd_Option_6916384a;
{ let __nm_s = v_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
let mut v_108: Arc<Vec<Tstrata_types_Value>>;
let mut x_109: Arc<Vec<Tstrata_types_Value>>;
let mut t_110: u8;
let mut t_112: u64;
let mut t_113: u64;
let mut x_128: u8;
let mut r_151: Tstd_Option_6916384a;
v_108 = __f0;
x_109 = v_108;
t_110 = 0u8;
t_112 = 0u64;
t_113 = (x_109.len() as u64);
'l_L_114: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_111: Tstrata_types_Value;
let mut r_127: u8;
if ((((t_112) >= (t_113)) as u8)) != 0 {
break 'l_L_114;
} else {
}
t_111 = x_109[__nm_ix(t_112)].clone();
if (t_110) != 0 {
r_127 = 1u8;
} else {
let mut r_126: u8;
{ let __nm_s = t_111.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_126 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_126 = 1u8;
}
_ => {
let mut t_116: u8;
t_116 = k_strata_kernel_query_plan_keyable_0352fa7a(t_111);
r_126 = ((t_116) ^ (1u8));
}
}
}
r_127 = r_126;
}
t_110 = r_127;
t_112 = (t_112).wrapping_add(1u64);
}
x_128 = t_110;
if (x_128) != 0 {
r_151 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86();
} else {
let mut t_129: Arc<Vec<Tstrata_types_Value>>;
let mut t_130: Arc<Vec<Tstrata_types_Value>>;
let mut t_132: u64;
let mut t_133: u64;
let mut x_142: Arc<Vec<Tstrata_types_Value>>;
let mut t_143: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut x_144: Tstd_Set_254f2e53;
let mut t_145: Big;
let mut t_146: Big;
let mut t_147: u8;
let mut r_150: Tstd_Option_6916384a;
t_129 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
t_130 = t_129;
t_132 = 0u64;
t_133 = (x_109.len() as u64);
'l_L_134: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_131: Tstrata_types_Value;
let mut r_141: Arc<Vec<Tstrata_types_Value>>;
if ((((t_132) >= (t_133)) as u8)) != 0 {
break 'l_L_134;
} else {
}
t_131 = x_109[__nm_ix(t_132)].clone();
{ let __nm_s = t_131.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_141 = t_130;
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_141 = t_130;
}
_ => {
r_141 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
}
}
t_130 = r_141;
t_132 = (t_132).wrapping_add(1u64);
}
x_142 = t_130;
t_143 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_144 = k_std_set_of_array_d383da05_u(t_143, x_142);
t_145 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_146 = k_std_set_size_94ca06e5(x_144.clone());
t_147 = __nm_blt(t_145, t_146);
if (t_147) != 0 {
r_150 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86();
} else {
let mut t_148: Arc<Vec<Tstrata_types_Value>>;
let mut t_149: Tstrata_kernel_query_plan_FilterAccess;
t_148 = k_std_set_elements_3363022d(x_144);
t_149 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(v_57.f_0, t_148)) };
r_150 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_149)) };
}
r_151 = r_150;
}
r_208 = r_151;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
let mut v_152: Arc<String>;
let mut t_153: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_154: Tstd_Option_c822ccc5;
let mut r_163: Arc<Vec<Tstrata_types_Value>>;
let mut x_164: Arc<Vec<Tstrata_types_Value>>;
let mut t_165: u8;
let mut t_167: u64;
let mut t_168: u64;
let mut x_183: u8;
let mut r_206: Tstd_Option_6916384a;
v_152 = __f0;
t_153 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_154 = k_std_map_get_ede6dc89_u(t_153, a2, v_152);
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_163 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_155: Tstrata_types_Value;
let mut r_162: Arc<Vec<Tstrata_types_Value>>;
v_155 = __f0;
{ let __nm_s = v_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C6(__f0) => {
let mut v_161: Arc<Vec<Tstrata_types_Value>>;
v_161 = __f0;
r_162 = v_161;
}
_ => {
r_162 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
}
}
}
r_163 = r_162;
}
_ => {
__nm_trap();
}
}
}
x_164 = r_163;
t_165 = 0u8;
t_167 = 0u64;
t_168 = (x_164.len() as u64);
'l_L_169: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_166: Tstrata_types_Value;
let mut r_182: u8;
if ((((t_167) >= (t_168)) as u8)) != 0 {
break 'l_L_169;
} else {
}
t_166 = x_164[__nm_ix(t_167)].clone();
if (t_165) != 0 {
r_182 = 1u8;
} else {
let mut r_181: u8;
{ let __nm_s = t_166.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_181 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_181 = 1u8;
}
_ => {
let mut t_171: u8;
t_171 = k_strata_kernel_query_plan_keyable_0352fa7a(t_166);
r_181 = ((t_171) ^ (1u8));
}
}
}
r_182 = r_181;
}
t_165 = r_182;
t_167 = (t_167).wrapping_add(1u64);
}
x_183 = t_165;
if (x_183) != 0 {
r_206 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86();
} else {
let mut t_184: Arc<Vec<Tstrata_types_Value>>;
let mut t_185: Arc<Vec<Tstrata_types_Value>>;
let mut t_187: u64;
let mut t_188: u64;
let mut x_197: Arc<Vec<Tstrata_types_Value>>;
let mut t_198: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>;
let mut x_199: Tstd_Set_254f2e53;
let mut t_200: Big;
let mut t_201: Big;
let mut t_202: u8;
let mut r_205: Tstd_Option_6916384a;
t_184 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
t_185 = t_184;
t_187 = 0u64;
t_188 = (x_164.len() as u64);
'l_L_189: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
let mut t_186: Tstrata_types_Value;
let mut r_196: Arc<Vec<Tstrata_types_Value>>;
if ((((t_187) >= (t_188)) as u8)) != 0 {
break 'l_L_189;
} else {
}
t_186 = x_164[__nm_ix(t_187)].clone();
{ let __nm_s = t_186.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_196 = t_185;
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_196 = t_185;
}
_ => {
r_196 = { let mut __t = t_185; let __v = t_186; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
}
}
t_185 = r_196;
t_187 = (t_187).wrapping_add(1u64);
}
x_197 = t_185;
t_198 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_199 = k_std_set_of_array_d383da05_u(t_198, x_197);
t_200 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_201 = k_std_set_size_94ca06e5(x_199.clone());
t_202 = __nm_blt(t_200, t_201);
if (t_202) != 0 {
r_205 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86();
} else {
let mut t_203: Arc<Vec<Tstrata_types_Value>>;
let mut t_204: Tstrata_kernel_query_plan_FilterAccess;
t_203 = k_std_set_elements_3363022d(x_199);
t_204 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(v_57.f_0, t_203)) };
r_205 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_204)) };
}
r_206 = r_205;
}
r_208 = r_206;
}
_ => {
r_208 = __nm_c52335b5669129a32();
}
}
}
r_211 = r_208;
return r_211;
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3(mut a0: Tstrata_types_CmpOp) -> Tstrata_types_CmpOp {
let mut r_0: Tstrata_types_CmpOp;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = __nm_c39be7b67c33bbd00();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = __nm_c948c4bcc47824dab();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = __nm_cd97ee056c543aca5();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = __nm_c4d585f84faff0289();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = __nm_c4dc67e8346867aff();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = __nm_c079952335442a15b();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<String>) -> Tstrata_types_Result_567d44e7 {
let mut x_0: u8;
let mut r_44: Tstrata_types_Result_567d44e7;
x_0 = k_std_str_starts_with_27c40306_u(a1.clone(), __nm_t4a083b85c2f932cb());
if (x_0) != 0 {
let mut t_1: Arc<String>;
t_1 = __nm_cat(a1, &*{" is a system attribute, which the record index does not hold"});
r_44 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_1)) };
} else {
let mut x_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_20: u8;
let mut r_43: Tstrata_types_Result_567d44e7;
x_2 = k_std_str_char_len_96e96389(a1.clone());
t_3 = Big::S(1i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_20 = 0u8;
} else {
let mut t_5: Big;
let mut t_6: u8;
let mut r_19: u8;
t_5 = Big::S(64i64);
t_6 = __nm_blt(t_5, x_2);
if (t_6) != 0 {
r_19 = 0u8;
} else {
let mut t_7: Big;
let mut t_8: u32;
let mut t_9: u8;
let mut r_18: u8;
t_7 = Big::S(0i64);
t_8 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_7);
t_9 = k_std_char_is_ascii_lower_bf9a6c9e(t_8);
if (t_9) != 0 {
let mut t_17: Arc<dyn Fn(u32) -> u8>;
t_17 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_query_plan_indexable_e8945287_u_l_10(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_18 = k_std_str_all_chars_2cab6ee1_u(a1.clone(), t_17);
} else {
r_18 = 0u8;
}
r_19 = r_18;
}
r_20 = r_19;
}
if (r_20) != 0 {
let mut x_21: Tstrata_types_FieldId;
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_23: Tstd_Option_0e9265c3;
let mut r_41: Tstrata_types_Result_567d44e7;
x_21 = Tstrata_types_FieldId { f_0: a1.clone() };
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_23 = k_std_map_get_57f6cd71_u(t_22, a0.f_2, x_21.clone());
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_24 = a0.f_0.f_0;
t_25 = __nm_cat(__nm_t4539b6b32416426e(), &*{t_24});
t_26 = __nm_cat(a1, &*{t_25});
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_26)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_27: Tstrata_types_FieldDef;
let mut r_40: Tstrata_types_Result_567d44e7;
v_27 = __f0;
{ let __nm_s = v_27.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
let mut r_34: u8;
let mut r_37: Tstrata_types_Result_567d44e7;
{ let __nm_s = v_27.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C5(__f0) => {
r_34 = 1u8;
}
_ => {
r_34 = 0u8;
}
}
}
if (r_34) != 0 {
let mut t_35: Arc<String>;
t_35 = __nm_cat(a1, &*{" is a list field, whose index holds its items, not its value"});
r_37 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_35)) };
} else {
let mut t_36: Tstd_Tuple2_0a298ea2;
t_36 = Tstd_Tuple2_0a298ea2 { f_0: x_21, f_1: v_27 };
r_37 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C0(t_36)) };
}
r_40 = r_37;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut t_39: Arc<String>;
t_39 = __nm_cat(a1, &*{" has a read condition, and candidates taken from its index would show through the order and the page boundaries what a reader may not read"});
r_40 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_39)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
} else {
let mut t_42: Arc<String>;
t_42 = __nm_cat(a1, &*{" is not a field name"});
r_43 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_42)) };
}
r_44 = r_43;
}
return r_44;
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_l_10(mut a0: u32) -> u8 {
let mut t_11: u8;
let mut r_16: u8;
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_11) != 0 {
r_16 = 1u8;
} else {
let mut t_12: u8;
let mut r_15: u8;
t_12 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_12) != 0 {
r_15 = 1u8;
} else {
let mut t_13: Big;
let mut t_14: Big;
t_13 = k_std_char_code_b1b749bb(a0);
t_14 = Big::S(95i64);
r_15 = __nm_beq(t_13, t_14);
}
r_16 = r_15;
}
return r_16;
}

pub fn k_strata_kernel_query_plan_keyable_0352fa7a(mut a0: Tstrata_types_Value) -> u8 {
let mut t_0: Big;
let mut t_1: Big;
t_0 = k_strata_kernel_limits_encoded_len_e589fe17(a0);
t_1 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
return __nm_ble(t_0, t_1);
}

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_e957be88 {
let mut r_50: Tstd_Option_e957be88;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
let mut t_1: u8;
let mut r_3: Tstd_Option_e957be88;
v_0 = __f0;
t_1 = k_strata_kernel_query_plan_scalar_669f4979(v_0.clone());
if (t_1) != 0 {
let mut t_2: Tstrata_kernel_query_plan_Operand;
t_2 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(v_0)) };
r_3 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_2)) };
} else {
r_3 = __nm_cf22da2df691ccc87();
}
r_50 = r_3;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_9: Arc<String>;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: u8;
let mut r_13: Tstd_Option_e957be88;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_d3ea80de_u(t_10, a1.f_3, v_9.clone());
if (t_11) != 0 {
let mut t_12: Tstrata_kernel_query_plan_Operand;
t_12 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C1(v_9)) };
r_13 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_12)) };
} else {
r_13 = __nm_cf22da2df691ccc87();
}
r_50 = r_13;
}
__nm_Tstrata_types_Expr::C5 => {
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d();
}
_ => {
r_50 = __nm_cf22da2df691ccc87();
}
}
}
return r_50;
}

fn k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d__nm_init() -> Tstd_Option_e957be88 {
let mut t_0: Tstrata_kernel_query_plan_Operand;
t_0 = __nm_ccf7bdee992812be3();
return Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d() -> Tstd_Option_e957be88 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d, k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d__nm_init)) }

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u(mut a0: Tstrata_kernel_query_plan_Operand, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstd_Option_c822ccc5 {
let mut r_11: Tstd_Option_c822ccc5;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
let mut v_0: Tstrata_types_Value;
v_0 = __f0;
r_11 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_0)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_3: Tstd_Option_c822ccc5;
let mut r_5: Tstrata_types_Value;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_ede6dc89_u(t_2, a1, v_1);
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_5 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_4: Tstrata_types_Value;
v_4 = __f0;
r_5 = v_4;
}
_ => {
__nm_trap();
}
}
}
r_11 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_5)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
let mut r_10: Tstd_Option_c822ccc5;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_661ee55f::C0 => {
r_10 = __nm_c12b78aca4344a45f();
}
__nm_Tstd_Option_661ee55f::C1(__f0) => {
let mut v_6: Tstrata_types_Principal;
let mut r_9: Tstd_Option_c822ccc5;
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_7: Tstrata_types_PrincipalId;
let mut t_8: Tstrata_types_Value;
v_7 = __f0;
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_7.f_0)) };
r_9 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_8)) };
}
_ => {
r_9 = k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3();
}
}
}
r_10 = r_9;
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

fn k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3__nm_init() -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value;
t_0 = __nm_c053eefea213274eb();
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3() -> Tstd_Option_c822ccc5 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3, k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3__nm_init)) }

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_0: u8;
let mut t_1: u8;
let mut t_2: u8;
let mut r_18: Tstrata_types_Result_6525f067;
t_0 = __nm_seq(&*{a1.as_str()}, &*{"$created_at"});
t_1 = __nm_seq(&*{a1.as_str()}, &*{"$updated_at"});
t_2 = ((t_0) | (t_1));
if (t_2) != 0 {
r_18 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
let mut t_3: u8;
let mut r_17: Tstrata_types_Result_6525f067;
t_3 = k_std_str_starts_with_27c40306_u(a1.clone(), __nm_t4a083b85c2f932cb());
if (t_3) != 0 {
let mut t_4: Arc<String>;
t_4 = __nm_cat(a1, &*{" is a system attribute the pair index does not order by (it orders by $created_at, $updated_at and integer and time fields)"});
r_17 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_4)) };
} else {
let mut t_5: Tstrata_types_Result_567d44e7;
let mut r_16: Tstrata_types_Result_6525f067;
t_5 = k_strata_kernel_query_plan_indexable_e8945287_u(a0, a1.clone());
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_6: Tstd_Tuple2_0a298ea2;
let mut t_7: Tstrata_types_FieldType;
let mut t_8: u8;
let mut r_14: Tstrata_types_Result_6525f067;
v_6 = __f0;
t_7 = v_6.f_1.f_2;
t_8 = k_strata_kernel_query_plan_rangeable_fa804c60(t_7);
if (t_8) != 0 {
r_14 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
let mut t_9: Big;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
t_9 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_10, &*{" bytes has no key, and references and truth values have no order)"});
t_12 = __nm_cat(__nm_tda199bfacab9eaf2(), &*{t_11});
t_13 = __nm_cat(a1, &*{t_12});
r_14 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_13)) };
}
r_16 = r_14;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_15: Arc<String>;
v_15 = __f0;
r_16 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_15)) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
}
r_18 = r_17;
}
return r_18;
}

fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2, k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init)) }

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut a2: Tstrata_types_OrderKey) -> Tstrata_types_Result_e4ffcd7d {
let mut t_0: Tstrata_types_Result_6525f067;
let mut r_75: Tstrata_types_Result_e4ffcd7d;
t_0 = k_strata_kernel_query_plan_orderable_1ea09936_u(a0.clone(), a2.f_0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_2: Tstd_Option_cd91190e;
let mut t_3: Tstd_Option_ac72a09a;
let mut t_4: Tstd_Tuple2_e4792496;
let mut t_5: Tstd_Tuple2_e4792496;
let mut t_7: u64;
let mut t_8: u64;
let mut x_35: Tstd_Tuple2_e4792496;
let mut t_36: Tstd_Tuple2_e4792496;
let mut t_38: u64;
let mut t_39: u64;
let mut x_65: Tstd_Tuple2_e4792496;
let mut r_70: Tstrata_types_Result_e4ffcd7d;
t_2 = __nm_c9d373b63f6c42c90();
t_3 = __nm_ce976b50b3a22bcf2();
t_4 = Tstd_Tuple2_e4792496 { f_0: t_2, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
let mut t_6: Tstd_Tuple2_059acdc9;
let mut r_34: Tstd_Tuple2_e4792496;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
let mut t_10: u8;
let mut r_32: Tstd_Tuple2_e4792496;
t_10 = __nm_seq(&*{t_6.f_0.as_str()}, &*{a2.f_0.as_str()});
if (t_10) != 0 {
r_32 = t_5;
} else {
let mut r_31: Tstd_Tuple2_e4792496;
{ let __nm_s = t_6.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_11: Tstrata_kernel_query_plan_Operand;
let mut t_12: Tstrata_types_Result_567d44e7;
let mut r_27: Tstd_Tuple2_e4792496;
v_11 = __f0;
t_12 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_6.f_0.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_13: Tstd_Tuple2_0a298ea2;
let mut t_14: Tstrata_kernel_query_plan_Probe;
let mut t_15: Tstrata_kernel_query_plan_PlanOrder;
let mut t_16: Tstrata_kernel_query_plan_IndexPlan;
let mut t_17: Tstd_Option_cd91190e;
v_13 = __f0;
t_14 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_11)) };
t_15 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_16 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_13.f_0, f_1: t_14, f_2: t_15 };
t_17 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_16)) };
r_27 = Tstd_Tuple2_e4792496 { f_0: t_17, f_1: t_5.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_18: Arc<String>;
let mut t_19: Tstd_Option_cd91190e;
let mut r_26: Tstd_Option_ac72a09a;
v_18 = __f0;
t_19 = __nm_c9d373b63f6c42c90();
{ let __nm_s = t_5.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
t_20 = __nm_cat(__nm_te624daf3a98cbb7d(), &*{v_18});
t_21 = __nm_cat(a2.f_0.clone(), &*{t_20});
t_22 = __nm_cat(__nm_t5903b5e6bc15b8ed(), &*{t_21});
t_23 = __nm_cat(t_6.f_0, &*{t_22});
t_24 = __nm_cat(__nm_t9da0d72fcbfcf519(), &*{t_23});
r_26 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_26 = t_5.f_1;
}
_ => {
__nm_trap();
}
}
}
r_27 = Tstd_Tuple2_e4792496 { f_0: t_19, f_1: r_26 };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_27;
}
_ => {
r_31 = t_5;
}
}
}
r_32 = r_31;
}
r_34 = r_32;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
r_34 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_34;
t_7 = (t_7).wrapping_add(1u64);
}
x_35 = t_5;
t_36 = x_35;
t_38 = 0u64;
t_39 = (a1.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
let mut t_37: Tstd_Tuple2_059acdc9;
let mut r_64: Tstd_Tuple2_e4792496;
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = a1[__nm_ix(t_38)].clone();
{ let __nm_s = t_36.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
let mut t_41: u8;
let mut r_62: Tstd_Tuple2_e4792496;
t_41 = __nm_seq(&*{t_37.f_0.as_str()}, &*{a2.f_0.as_str()});
if (t_41) != 0 {
r_62 = t_36;
} else {
let mut r_61: Tstd_Tuple2_e4792496;
{ let __nm_s = t_37.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_43: Tstrata_kernel_query_plan_Probe;
let mut t_44: Tstrata_types_Result_567d44e7;
let mut r_58: Tstd_Tuple2_e4792496;
v_43 = __f0;
t_44 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_37.f_0.clone());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_45: Tstd_Tuple2_0a298ea2;
let mut t_46: Tstrata_kernel_query_plan_PlanOrder;
let mut t_47: Tstrata_kernel_query_plan_IndexPlan;
let mut t_48: Tstd_Option_cd91190e;
v_45 = __f0;
t_46 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_47 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_45.f_0, f_1: v_43, f_2: t_46 };
t_48 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_47)) };
r_58 = Tstd_Tuple2_e4792496 { f_0: t_48, f_1: t_36.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_49: Arc<String>;
let mut t_50: Tstd_Option_cd91190e;
let mut r_57: Tstd_Option_ac72a09a;
v_49 = __f0;
t_50 = __nm_c9d373b63f6c42c90();
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
t_51 = __nm_cat(__nm_te624daf3a98cbb7d(), &*{v_49});
t_52 = __nm_cat(a2.f_0.clone(), &*{t_51});
t_53 = __nm_cat(__nm_t5903b5e6bc15b8ed(), &*{t_52});
t_54 = __nm_cat(t_37.f_0, &*{t_53});
t_55 = __nm_cat(__nm_t9da0d72fcbfcf519(), &*{t_54});
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_57 = t_36.f_1;
}
_ => {
__nm_trap();
}
}
}
r_58 = Tstd_Tuple2_e4792496 { f_0: t_50, f_1: r_57 };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_58;
}
_ => {
r_61 = t_36;
}
}
}
r_62 = r_61;
}
r_64 = r_62;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
r_64 = t_36;
}
_ => {
__nm_trap();
}
}
}
t_36 = r_64;
t_38 = (t_38).wrapping_add(1u64);
}
x_65 = t_36;
{ let __nm_s = x_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd91190e::C0 => {
let mut r_68: Arc<String>;
{ let __nm_s = x_65.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_66: Arc<String>;
t_66 = __nm_cat(a2.f_0, &*{") would serve."});
r_68 = __nm_cat(__nm_t2b06a397736a6827(), &*{t_66});
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_67: Arc<String>;
v_67 = __f0;
r_68 = v_67;
}
_ => {
__nm_trap();
}
}
}
r_70 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(r_68)) };
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
let mut v_69: Tstrata_kernel_query_plan_IndexPlan;
v_69 = __f0;
r_70 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(v_69)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_70;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
v_71 = __f0;
t_72 = __nm_cat(__nm_ta45055dd782b6bf5(), &*{v_71});
t_73 = __nm_cat(a2.f_0, &*{t_72});
t_74 = __nm_cat(__nm_tde17a19a338f845f(), &*{t_73});
r_75 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(t_74)) };
}
_ => {
__nm_trap();
}
}
}
return r_75;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_c840c1c2;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: u8;
let mut r_25: Tstd_Option_ac72a09a;
let mut x_26: Tstd_Option_ac72a09a;
let mut r_164: Arc<String>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a1.f_1.clone());
t_2 = Big::S(1i64);
t_3 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
r_25 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o0(a1.clone(), a0.clone());
} else {
r_25 = __nm_ce976b50b3a22bcf2();
}
x_26 = r_25;
{ let __nm_s = x_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_164 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o1(a1, a0, x_1);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_163: Arc<String>;
v_163 = __f0;
r_164 = v_163;
}
_ => {
__nm_trap();
}
}
}
return r_164;
}

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_1: Tstrata_types_OrderKey;
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: __nm_tdecd1579a174b819(), f_1: 0u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5() -> Arc<Vec<Tstrata_types_OrderKey>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5, k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5__nm_init)) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762__nm_init() -> Arc<Vec<Tstd_Tuple2_059acdc9>> {
return Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762, k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762__nm_init)) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0() -> Arc<Vec<Tstrata_types_Expr>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0, k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0__nm_init)) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
return Arc::new(Vec::<Tstrata_types_OrderKey>::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b() -> Arc<Vec<Tstrata_types_OrderKey>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b, k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b__nm_init)) }

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o0(mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Option_ac72a09a {
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_9: Tstrata_types_QueryDef;
let mut x_10: Tstrata_kernel_query_plan_QueryPlan;
let mut r_15: Tstd_Option_ac72a09a;
let mut r_24: Tstd_Option_ac72a09a;
let mut r_25: Tstd_Option_ac72a09a;
t_5 = Big::S(0i64);
t_6 = Big::S(1i64);
t_7 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_7.clone(), t_5.clone()), t_6.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{"array: out of bounds"});
} else {
}
t_8 = __nm_arr_slice("strata.kernel.query_plan.plan_hint", a1.f_4.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(t_6)) as u64));
t_9 = Tstrata_types_QueryDef { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: t_8, f_5: a1.f_5, f_6: a1.f_6, f_7: a1.f_7, f_8: a1.f_8 };
x_10 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0, t_9);
{ let __nm_s = x_10.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_15 = __nm_ce976b50b3a22bcf2();
}
_ => {
let mut t_11: Arc<String>;
t_11 = k_strata_kernel_query_plan_describe_e06a09b4(x_10);
r_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
}
}
{ let __nm_s = r_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_24 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: Tstrata_types_OrderKey;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
v_16 = __f0;
t_17 = Big::S(0i64);
t_18 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_ble(t_18, t_17.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{"array: out of bounds"});
} else {
}
t_19 = {a1.f_4}[__nm_ix(((__nm_btos(t_17)) as u64))].clone();
t_20 = __nm_cat(__nm_t6a6e9f79ab2f109a(), &*{t_19.f_0});
t_21 = __nm_cat(t_20, &*{" alone would let "});
t_22 = __nm_cat(t_21, &*{v_16});
t_23 = __nm_cat(t_22, &*{" serve it"});
r_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_24;
return r_25;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o1(mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema, mut x_1: Tstd_Option_c840c1c2) -> Arc<String> {
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: u8;
let mut r_73: Tstd_Option_ac72a09a;
let mut x_74: Tstd_Option_ac72a09a;
let mut r_162: Arc<String>;
let mut r_164: Arc<String>;
t_27 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_28 = Big::S(1i64);
t_29 = __nm_beq(t_27, t_28);
if (t_29) != 0 {
r_73 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o2(a1.clone(), a0.clone());
} else {
r_73 = __nm_ce976b50b3a22bcf2();
}
x_74 = r_73;
{ let __nm_s = x_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_162 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o3(x_1, a1, a0);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_161: Arc<String>;
v_161 = __f0;
r_162 = v_161;
}
_ => {
__nm_trap();
}
}
}
r_164 = r_162;
return r_164;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o2(mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Option_ac72a09a {
let mut t_30: Big;
let mut t_31: Big;
let mut x_32: Tstrata_types_OrderKey;
let mut t_33: u8;
let mut t_34: u8;
let mut r_47: Tstd_Option_ac72a09a;
let mut x_48: Tstd_Option_ac72a09a;
let mut r_72: Tstd_Option_ac72a09a;
let mut r_73: Tstd_Option_ac72a09a;
t_30 = Big::S(0i64);
t_31 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_31, t_30.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{"array: out of bounds"});
} else {
}
x_32 = {a1.f_4}[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
t_33 = __nm_seq(&*{x_32.f_0.as_str()}, &*{"$id"});
t_34 = ((t_33) & (x_32.f_1.clone()));
if (t_34) != 0 {
let mut t_35: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_36: Tstrata_types_QueryDef;
let mut x_37: Tstrata_kernel_query_plan_QueryPlan;
let mut r_42: Tstd_Option_ac72a09a;
let mut r_46: Tstd_Option_ac72a09a;
t_35 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5();
t_36 = Tstrata_types_QueryDef { f_0: a1.f_0.clone(), f_1: a1.f_1.clone(), f_2: a1.f_2.clone(), f_3: a1.f_3.clone(), f_4: t_35, f_5: a1.f_5.clone(), f_6: a1.f_6.clone(), f_7: a1.f_7.clone(), f_8: a1.f_8.clone() };
x_37 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_36);
{ let __nm_s = x_37.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_42 = __nm_ce976b50b3a22bcf2();
}
_ => {
let mut t_38: Arc<String>;
t_38 = k_strata_kernel_query_plan_describe_e06a09b4(x_37);
r_42 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_38)) };
}
}
}
{ let __nm_s = r_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_46 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
v_43 = __f0;
t_44 = __nm_cat(__nm_t6a1db77760887d20(), &*{v_43});
t_45 = __nm_cat(t_44, &*{" serve it"});
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_45)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
} else {
r_47 = __nm_ce976b50b3a22bcf2();
}
x_48 = r_47;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_49: u8;
let mut t_50: u8;
let mut r_70: Tstd_Option_ac72a09a;
t_49 = __nm_seq(&*{x_32.f_0.as_str()}, &*{"$created_at"});
t_50 = ((t_49) ^ (1u8));
if (t_50) != 0 {
let mut t_51: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_52: Tstrata_types_OrderKey;
let mut t_53: Arc<Vec<Tstrata_types_OrderKey>>;
let mut t_54: Tstrata_types_QueryDef;
let mut x_55: Tstrata_kernel_query_plan_QueryPlan;
let mut r_60: Tstd_Option_ac72a09a;
let mut r_69: Tstd_Option_ac72a09a;
t_51 = k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b();
t_52 = Tstrata_types_OrderKey { f_0: __nm_t6bb5503a21e16070(), f_1: x_32.f_1.clone() };
t_53 = { let mut __t = t_51; let __v = t_52; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
t_54 = Tstrata_types_QueryDef { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: t_53, f_5: a1.f_5, f_6: a1.f_6, f_7: a1.f_7, f_8: a1.f_8 };
x_55 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0, t_54);
{ let __nm_s = x_55.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_60 = __nm_ce976b50b3a22bcf2();
}
_ => {
let mut t_56: Arc<String>;
t_56 = k_strata_kernel_query_plan_describe_e06a09b4(x_55);
r_60 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_56)) };
}
}
}
{ let __nm_s = r_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_69 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_61: Arc<String>;
let mut r_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
v_61 = __f0;
if (x_32.f_1) != 0 {
r_62 = __nm_t9ae148c12cb7e34d();
} else {
r_62 = __nm_t3776096e9733584b();
}
t_63 = __nm_cat(__nm_t871d51c0287bd553(), &*{r_62});
t_64 = __nm_cat(t_63, &*{" instead of "});
t_65 = __nm_cat(t_64, &*{x_32.f_0});
t_66 = __nm_cat(t_65, &*{" would let "});
t_67 = __nm_cat(t_66, &*{v_61});
t_68 = __nm_cat(t_67, &*{" serve it"});
r_69 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_68)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
} else {
r_70 = __nm_ce976b50b3a22bcf2();
}
r_72 = r_70;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_71: Arc<String>;
v_71 = __f0;
r_72 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_71)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
return r_73;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o3(mut x_1: Tstd_Option_c840c1c2, mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Arc<String> {
let mut r_160: Arc<String>;
let mut r_162: Arc<String>;
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_75: Arc<String>;
t_75 = a1.f_1.f_0;
r_160 = __nm_cat(t_75, &*{" is not an object type"});
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_76: Tstrata_types_ObjectTypeDef;
v_76 = __f0;
r_160 = k_strata_kernel_query_plan_plan_hint_8300d443_u_o4(v_76, a0, a1);
}
_ => {
__nm_trap();
}
}
}
r_162 = r_160;
return r_162;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_o4(mut v_76: Tstrata_types_ObjectTypeDef, mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Arc<String> {
let mut t_77: Arc<Vec<Tstd_Tuple2_0a298ea2>>;
let mut t_78: Tstd_Option_ac72a09a;
let mut t_79: Tstd_Option_ac72a09a;
let mut t_81: u64;
let mut t_82: u64;
let mut x_111: Tstd_Option_ac72a09a;
let mut r_159: Arc<String>;
let mut r_160: Arc<String>;
t_77 = k_std_map_entries_c5154c12(v_76.f_2.clone());
t_78 = __nm_ce976b50b3a22bcf2();
t_79 = t_78;
t_81 = 0u64;
t_82 = (t_77.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
let mut t_80: Tstd_Tuple2_0a298ea2;
let mut r_110: Tstd_Option_ac72a09a;
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = t_77[__nm_ix(t_81)].clone();
{ let __nm_s = t_79.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_84: Tstd_Option_28e54c83;
let mut r_108: Tstd_Option_ac72a09a;
t_84 = t_80.f_1.f_6.clone();
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_108 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut t_86: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_87: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_88: Tstd_Option_28e54c83;
let mut t_89: Tstrata_types_FieldDef;
let mut t_90: Tstd_Map_32c06dab;
let mut t_91: Tstrata_types_ObjectTypeDef;
let mut t_92: Tstd_Map_8000f1a8;
let mut x_93: Tstrata_types_TenantSchema;
let mut x_94: Tstrata_kernel_query_plan_QueryPlan;
let mut r_99: Tstd_Option_ac72a09a;
let mut x_100: Tstd_Option_ac72a09a;
let mut r_107: Tstd_Option_ac72a09a;
t_86 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_87 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_88 = __nm_c1cb97e7aea4839a7();
t_89 = Tstrata_types_FieldDef { f_6: t_88, ..t_80.f_1 };
t_90 = k_std_map_insert_26864234_u(t_87, v_76.f_2.clone(), t_80.f_0.clone(), t_89);
t_91 = Tstrata_types_ObjectTypeDef { f_0: v_76.f_0.clone(), f_1: v_76.f_1.clone(), f_2: t_90, f_3: v_76.f_3.clone(), f_4: v_76.f_4.clone(), f_5: v_76.f_5.clone(), f_6: v_76.f_6.clone(), f_7: v_76.f_7.clone(), f_8: v_76.f_8.clone(), f_9: v_76.f_9.clone(), f_10: v_76.f_10.clone() };
t_92 = k_std_map_insert_45005843_u(t_86, a0.f_1.clone(), a1.f_1.clone(), t_91);
x_93 = Tstrata_types_TenantSchema { f_0: a0.f_0.clone(), f_1: t_92, f_2: a0.f_2.clone(), f_3: a0.f_3.clone(), f_4: a0.f_4.clone(), f_5: a0.f_5.clone(), f_6: a0.f_6.clone(), f_7: a0.f_7.clone(), f_8: a0.f_8.clone(), f_9: a0.f_9.clone(), f_10: a0.f_10.clone(), f_11: a0.f_11.clone(), f_12: a0.f_12.clone(), f_13: a0.f_13.clone(), f_14: a0.f_14.clone(), f_15: a0.f_15.clone(), f_16: a0.f_16.clone(), f_17: a0.f_17.clone(), f_18: a0.f_18.clone(), f_19: a0.f_19.clone(), f_20: a0.f_20.clone(), f_21: a0.f_21.clone(), f_22: a0.f_22.clone(), f_23: a0.f_23.clone(), f_24: a0.f_24.clone() };
x_94 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_93, a1.clone());
{ let __nm_s = x_94.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
r_99 = __nm_ce976b50b3a22bcf2();
}
_ => {
let mut t_95: Arc<String>;
t_95 = k_strata_kernel_query_plan_describe_e06a09b4(x_94);
r_99 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_95)) };
}
}
}
x_100 = r_99;
{ let __nm_s = x_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_107 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
v_101 = __f0;
t_102 = t_80.f_0.f_0;
t_103 = __nm_cat(__nm_t71d191587f248ff5(), &*{t_102});
t_104 = __nm_cat(t_103, &*{" would let "});
t_105 = __nm_cat(t_104, &*{v_101});
t_106 = __nm_cat(t_105, &*{" serve it (a field with a read condition is never indexed, so that neither the order nor the page boundaries show it)"});
r_107 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_106)) };
}
_ => {
__nm_trap();
}
}
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_110 = t_79;
}
_ => {
__nm_trap();
}
}
}
t_79 = r_110;
t_81 = (t_81).wrapping_add(1u64);
}
x_111 = t_79;
{ let __nm_s = x_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_114: Arc<Vec<Tstrata_types_Expr>>;
let mut t_115: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_116: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_118: u64;
let mut t_119: u64;
let mut x_124: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_125: Tstd_Option_ac72a09a;
let mut t_126: Tstd_Option_ac72a09a;
let mut t_128: u64;
let mut t_129: u64;
let mut r_157: Arc<String>;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_114 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_112: Tstrata_types_Expr;
let mut t_113: Arc<Vec<Tstrata_types_Expr>>;
v_112 = __f0.clone();
t_113 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0();
r_114 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_112, t_113);
}
_ => {
__nm_trap();
}
}
}
t_115 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762();
t_116 = t_115;
t_118 = 0u64;
t_119 = (r_114.len() as u64);
'l_L_120: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
let mut t_117: Tstrata_types_Expr;
let mut t_121: Tstd_Option_51a4190c;
let mut r_123: Arc<Vec<Tstd_Tuple2_059acdc9>>;
if ((((t_118) >= (t_119)) as u8)) != 0 {
break 'l_L_120;
} else {
}
t_117 = r_114[__nm_ix(t_118)].clone();
t_121 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_117, a1.clone());
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_123 = t_116;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
let mut v_122: Tstd_Tuple2_059acdc9;
v_122 = __f0;
r_123 = { let mut __t = t_116; let __v = v_122; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_116 = r_123;
t_118 = (t_118).wrapping_add(1u64);
}
x_124 = t_116;
t_125 = __nm_ce976b50b3a22bcf2();
t_126 = t_125;
t_128 = 0u64;
t_129 = (x_124.len() as u64);
'l_L_130: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
let mut t_127: Tstd_Tuple2_059acdc9;
let mut r_137: Tstd_Option_ac72a09a;
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = x_124[__nm_ix(t_128)].clone();
{ let __nm_s = t_126.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_135: Tstd_Option_ac72a09a;
{ let __nm_s = t_127.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
r_135 = __nm_ce976b50b3a22bcf2();
}
_ => {
r_135 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_127.f_0)) };
}
}
}
r_137 = r_135;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_137 = t_126;
}
_ => {
__nm_trap();
}
}
}
t_126 = r_137;
t_128 = (t_128).wrapping_add(1u64);
}
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_157 = __nm_tb1f55019edfbfc76();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_138: Arc<String>;
let mut t_139: Big;
let mut t_140: Big;
let mut t_141: u8;
let mut r_156: Arc<String>;
v_138 = __f0;
t_139 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_140 = Big::S(1i64);
t_141 = __nm_beq(t_139, t_140);
if (t_141) != 0 {
let mut t_142: Big;
let mut t_143: Big;
let mut t_144: Tstrata_types_OrderKey;
let mut t_145: Tstrata_types_Result_e4ffcd7d;
let mut r_155: Arc<String>;
t_142 = Big::S(0i64);
t_143 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_142.clone(), Big::S(0i64))) | (__nm_ble(t_143, t_142.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{"array: out of bounds"});
} else {
}
t_144 = a1.f_4[__nm_ix(((__nm_btos(t_142)) as u64))].clone();
t_145 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_76, x_124, t_144);
{ let __nm_s = t_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
r_155 = __nm_tc490a2243ff5a703();
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
let mut v_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Big;
let mut t_151: Big;
let mut t_152: Tstrata_types_OrderKey;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
v_147 = __f0;
t_148 = __nm_cat(__nm_t9fc180af8cfd53c8(), &*{v_138});
t_149 = __nm_cat(t_148, &*{", "});
t_150 = Big::S(0i64);
t_151 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_150.clone(), Big::S(0i64))) | (__nm_ble(t_151, t_150.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{"array: out of bounds"});
} else {
}
t_152 = {a1.f_4}[__nm_ix(((__nm_btos(t_150)) as u64))].clone();
t_153 = __nm_cat(t_149, &*{t_152.f_0});
t_154 = __nm_cat(t_153, &*{") is the one its filter and order point at, and "});
r_155 = __nm_cat(t_154, &*{v_147});
}
_ => {
__nm_trap();
}
}
}
r_156 = r_155;
} else {
r_156 = __nm_tb1f55019edfbfc76();
}
r_157 = r_156;
}
_ => {
__nm_trap();
}
}
}
r_159 = r_157;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_158: Arc<String>;
v_158 = __f0;
r_159 = v_158;
}
_ => {
__nm_trap();
}
}
}
r_160 = r_159;
return r_160;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_192: Tstrata_kernel_query_plan_QueryPlan;
x_0 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_1, x_0.clone());
if (t_2) != 0 {
r_192 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435();
} else {
r_192 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o0(x_0, a1, a0);
}
return r_192;
}

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init() -> Arc<Vec<Tstd_Tuple2_3e60253a>> {
return Arc::new(Vec::<Tstd_Tuple2_3e60253a>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c() -> Arc<Vec<Tstd_Tuple2_3e60253a>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c, k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__nm_t7d088546e4384d00())) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912() -> Tstrata_kernel_query_plan_QueryPlan { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912, k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208() -> Arc<Vec<Tstrata_types_Expr>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208, k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init() -> Arc<Vec<Tstd_Tuple2_059acdc9>> {
return Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65, k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__nm_t6ff621dbdc720f9a())) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435() -> Tstrata_kernel_query_plan_QueryPlan { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435, k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init)) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> {
return Arc::new(Vec::<Tstrata_kernel_query_plan_Atom>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db, k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init)) }

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o0(mut x_0: Big, mut a1: Tstrata_types_QueryDef, mut a0: Tstrata_types_TenantSchema) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_3: Big;
let mut t_4: u8;
let mut r_12: Tstd_Option_b0897ed0;
let mut x_13: Tstd_Option_b0897ed0;
let mut r_191: Tstrata_kernel_query_plan_QueryPlan;
let mut r_192: Tstrata_kernel_query_plan_QueryPlan;
t_3 = Big::S(0i64);
t_4 = __nm_beq(x_0, t_3);
if (t_4) != 0 {
r_12 = __nm_cfd7a0b61ec6c5d34();
} else {
r_12 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o1(a1.clone());
}
x_13 = r_12;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
let mut r_17: Tstrata_kernel_query_plan_QueryPlan;
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
r_17 = __nm_c5581865b997b95ce();
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
let mut v_14: Tstrata_types_OrderKey;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
v_14 = __f0;
t_15 = __nm_cat(__nm_te951750f2c5ba3b7(), &*{v_14.f_0});
t_16 = __nm_cat(t_15, &*{": a record without a value of the field takes part in the order, and the index holds no entry for a missing value"});
r_17 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_16)) };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_17;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_18: Tstrata_types_Expr;
v_18 = __f0.clone();
r_191 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o2(a0, a1, v_18, x_13);
}
_ => {
__nm_trap();
}
}
}
r_192 = r_191;
return r_192;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o1(mut a1: Tstrata_types_QueryDef) -> Tstd_Option_b0897ed0 {
let mut t_5: Big;
let mut t_6: Big;
let mut x_7: Tstrata_types_OrderKey;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: u8;
let mut r_11: Tstd_Option_b0897ed0;
let mut r_12: Tstd_Option_b0897ed0;
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_query", &*{"array: out of bounds"});
} else {
}
x_7 = {a1.f_4}[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
t_8 = __nm_seq(&*{x_7.f_0.as_str()}, &*{"$id"});
t_9 = ((x_7.f_1.clone()) ^ (1u8));
t_10 = ((t_8) & (t_9));
if (t_10) != 0 {
r_11 = __nm_cfd7a0b61ec6c5d34();
} else {
r_11 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C1(x_7)) };
}
r_12 = r_11;
return r_12;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o2(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut v_18: Tstrata_types_Expr, mut x_13: Tstd_Option_b0897ed0) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_20: Tstd_Option_c840c1c2;
let mut r_190: Tstrata_kernel_query_plan_QueryPlan;
let mut r_191: Tstrata_kernel_query_plan_QueryPlan;
t_19 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_20 = k_std_map_get_72d7be2b_u(t_19, a0.f_1, a1.f_1.clone());
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
t_21 = a1.f_1.f_0;
t_22 = __nm_cat(t_21, &*{" is not an object type"});
r_190 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_22)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_23: Tstrata_types_ObjectTypeDef;
v_23 = __f0;
r_190 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o3(v_18, a1, x_13, v_23);
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
return r_191;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o3(mut v_18: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef, mut x_13: Tstd_Option_b0897ed0, mut v_23: Tstrata_types_ObjectTypeDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_24: Arc<Vec<Tstrata_types_Expr>>;
let mut x_25: Arc<Vec<Tstrata_types_Expr>>;
let mut t_26: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_27: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut t_29: u64;
let mut t_30: u64;
let mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>;
let mut r_189: Tstrata_kernel_query_plan_QueryPlan;
let mut r_190: Tstrata_kernel_query_plan_QueryPlan;
t_24 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208();
x_25 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_18, t_24);
t_26 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65();
t_27 = t_26;
t_29 = 0u64;
t_30 = (x_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_28: Tstrata_types_Expr;
let mut t_32: Tstd_Option_51a4190c;
let mut r_34: Arc<Vec<Tstd_Tuple2_059acdc9>>;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = x_25[__nm_ix(t_29)].clone();
t_32 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_28, a1.clone());
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_34 = t_27;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
let mut v_33: Tstd_Tuple2_059acdc9;
v_33 = __f0;
r_34 = { let mut __t = t_27; let __v = v_33; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_27 = r_34;
t_29 = (t_29).wrapping_add(1u64);
}
x_35 = t_27;
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
r_189 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o4(x_35, v_23);
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
let mut v_92: Tstrata_types_OrderKey;
v_92 = __f0;
r_189 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o5(v_92, v_23, x_35);
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
return r_190;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o4(mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut v_23: Tstrata_types_ObjectTypeDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_36: Tstd_Option_4d2b4fbd;
let mut t_37: Tstd_Option_ac72a09a;
let mut t_38: Tstd_Tuple2_1aab4c24;
let mut t_39: Tstd_Tuple2_1aab4c24;
let mut t_41: u64;
let mut t_42: u64;
let mut x_63: Tstd_Tuple2_1aab4c24;
let mut t_64: Tstd_Tuple2_1aab4c24;
let mut t_66: u64;
let mut t_67: u64;
let mut x_87: Tstd_Tuple2_1aab4c24;
let mut r_91: Tstrata_kernel_query_plan_QueryPlan;
let mut r_189: Tstrata_kernel_query_plan_QueryPlan;
t_36 = __nm_c89ca33b24182fe79();
t_37 = __nm_ce976b50b3a22bcf2();
t_38 = Tstd_Tuple2_1aab4c24 { f_0: t_36, f_1: t_37 };
t_39 = t_38;
t_41 = 0u64;
t_42 = (x_35.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_40: Tstd_Tuple2_059acdc9;
let mut r_62: Tstd_Tuple2_1aab4c24;
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = x_35[__nm_ix(t_41)].clone();
{ let __nm_s = t_40.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_44: Tstrata_kernel_query_plan_Operand;
let mut r_58: Tstd_Tuple2_1aab4c24;
v_44 = __f0;
{ let __nm_s = t_39.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
let mut t_45: Tstrata_types_Result_567d44e7;
let mut r_56: Tstd_Tuple2_1aab4c24;
t_45 = k_strata_kernel_query_plan_indexable_e8945287_u(v_23.clone(), t_40.f_0);
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_46: Tstd_Tuple2_0a298ea2;
let mut t_47: Tstrata_kernel_query_plan_Probe;
let mut t_48: Tstrata_kernel_query_plan_PlanOrder;
let mut t_49: Tstrata_kernel_query_plan_IndexPlan;
let mut t_50: Tstrata_kernel_query_plan_QueryPlan;
let mut t_51: Tstd_Option_4d2b4fbd;
v_46 = __f0;
t_47 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_44)) };
t_48 = __nm_ce452cf717c83a965();
t_49 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_46.f_0, f_1: t_47, f_2: t_48 };
t_50 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_49)) };
t_51 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_50)) };
r_56 = Tstd_Tuple2_1aab4c24 { f_0: t_51, f_1: t_39.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_52: Arc<String>;
let mut t_53: Tstd_Option_4d2b4fbd;
let mut r_55: Tstd_Option_ac72a09a;
v_52 = __f0;
t_53 = __nm_c89ca33b24182fe79();
{ let __nm_s = t_39.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_55 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_52)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_55 = t_39.f_1;
}
_ => {
__nm_trap();
}
}
}
r_56 = Tstd_Tuple2_1aab4c24 { f_0: t_53, f_1: r_55 };
}
_ => {
__nm_trap();
}
}
}
r_58 = r_56;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
r_58 = t_39;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_58;
}
_ => {
r_62 = t_39;
}
}
}
t_39 = r_62;
t_41 = (t_41).wrapping_add(1u64);
}
x_63 = t_39;
t_64 = x_63;
t_66 = 0u64;
t_67 = (x_35.len() as u64);
'l_L_68: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_65: Tstd_Tuple2_059acdc9;
let mut r_86: Tstd_Tuple2_1aab4c24;
if ((((t_66) >= (t_67)) as u8)) != 0 {
break 'l_L_68;
} else {
}
t_65 = x_35[__nm_ix(t_66)].clone();
{ let __nm_s = t_65.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_70: Tstrata_kernel_query_plan_Probe;
let mut r_83: Tstd_Tuple2_1aab4c24;
v_70 = __f0;
{ let __nm_s = t_64.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
let mut t_71: Tstrata_types_Result_567d44e7;
let mut r_81: Tstd_Tuple2_1aab4c24;
t_71 = k_strata_kernel_query_plan_indexable_e8945287_u(v_23.clone(), t_65.f_0);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_72: Tstd_Tuple2_0a298ea2;
let mut t_73: Tstrata_kernel_query_plan_PlanOrder;
let mut t_74: Tstrata_kernel_query_plan_IndexPlan;
let mut t_75: Tstrata_kernel_query_plan_QueryPlan;
let mut t_76: Tstd_Option_4d2b4fbd;
v_72 = __f0;
t_73 = __nm_ce452cf717c83a965();
t_74 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_72.f_0, f_1: v_70, f_2: t_73 };
t_75 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_74)) };
t_76 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_75)) };
r_81 = Tstd_Tuple2_1aab4c24 { f_0: t_76, f_1: t_64.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_77: Arc<String>;
let mut t_78: Tstd_Option_4d2b4fbd;
let mut r_80: Tstd_Option_ac72a09a;
v_77 = __f0;
t_78 = __nm_c89ca33b24182fe79();
{ let __nm_s = t_64.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_80 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_77)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_80 = t_64.f_1;
}
_ => {
__nm_trap();
}
}
}
r_81 = Tstd_Tuple2_1aab4c24 { f_0: t_78, f_1: r_80 };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_81;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
r_83 = t_64;
}
_ => {
__nm_trap();
}
}
}
r_86 = r_83;
}
_ => {
r_86 = t_64;
}
}
}
t_64 = r_86;
t_66 = (t_66).wrapping_add(1u64);
}
x_87 = t_64;
{ let __nm_s = x_87.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d2b4fbd::C0 => {
let mut r_89: Arc<String>;
{ let __nm_s = x_87.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_89 = __nm_tf70a09c2b56fff15();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_88: Arc<String>;
v_88 = __f0;
r_89 = v_88;
}
_ => {
__nm_trap();
}
}
}
r_91 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(r_89)) };
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
let mut v_90: Tstrata_kernel_query_plan_QueryPlan;
v_90 = __f0;
r_91 = v_90;
}
_ => {
__nm_trap();
}
}
}
r_189 = r_91;
return r_189;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o5(mut v_92: Tstrata_types_OrderKey, mut v_23: Tstrata_types_ObjectTypeDef, mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_93: u8;
let mut r_188: Tstrata_kernel_query_plan_QueryPlan;
let mut r_189: Tstrata_kernel_query_plan_QueryPlan;
t_93 = __nm_seq(&*{v_92.f_0.as_str()}, &*{"$id"});
if (t_93) != 0 {
r_188 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912();
} else {
r_188 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o6(v_23, v_92, x_35);
}
r_189 = r_188;
return r_189;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o6(mut v_23: Tstrata_types_ObjectTypeDef, mut v_92: Tstrata_types_OrderKey, mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_94: Tstrata_types_Result_567d44e7;
let mut r_177: Tstrata_types_Result_e38d6b4c;
let mut x_178: Tstrata_types_Result_e38d6b4c;
let mut r_187: Tstrata_kernel_query_plan_QueryPlan;
let mut r_188: Tstrata_kernel_query_plan_QueryPlan;
t_94 = k_strata_kernel_query_plan_indexable_e8945287_u(v_23.clone(), v_92.f_0.clone());
{ let __nm_s = t_94;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
let mut v_95: Tstd_Tuple2_0a298ea2;
v_95 = __f0;
r_177 = k_strata_kernel_query_plan_plan_query_4ad84954_u_o7(x_35.clone(), v_92.clone(), v_95);
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
let mut v_173: Arc<String>;
let mut t_174: Arc<String>;
let mut t_175: Arc<String>;
let mut t_176: Arc<String>;
v_173 = __f0;
t_174 = __nm_cat(__nm_t9f017a9d645012c2(), &*{v_92.f_0.as_str()});
t_175 = __nm_cat(t_174, &*{": "});
t_176 = __nm_cat(t_175, &*{v_173});
r_177 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_176)) };
}
_ => {
__nm_trap();
}
}
}
x_178 = r_177;
{ let __nm_s = x_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e38d6b4c::C0(__f0) => {
let mut v_179: Tstrata_kernel_query_plan_QueryPlan;
v_179 = __f0;
r_187 = v_179;
}
__nm_Tstrata_types_Result_e38d6b4c::C1(__f0) => {
let mut v_180: Arc<String>;
let mut t_181: Tstrata_types_Result_e4ffcd7d;
let mut r_186: Tstrata_kernel_query_plan_QueryPlan;
v_180 = __f0;
t_181 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_23, x_35, v_92);
{ let __nm_s = t_181;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
let mut v_182: Tstrata_kernel_query_plan_IndexPlan;
v_182 = __f0;
r_186 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(v_182)) };
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
let mut v_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
v_183 = __f0;
t_184 = __nm_cat(v_180, &*{"; and "});
t_185 = __nm_cat(t_184, &*{v_183});
r_186 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_185)) };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_186;
}
_ => {
__nm_trap();
}
}
}
r_188 = r_187;
return r_188;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_o7(mut x_35: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut v_92: Tstrata_types_OrderKey, mut v_95: Tstd_Tuple2_0a298ea2) -> Tstrata_types_Result_e38d6b4c {
let mut t_96: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
let mut t_97: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
let mut t_99: u64;
let mut t_100: u64;
let mut x_104: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
let mut t_105: Tstd_Option_e957be88;
let mut t_106: Tstd_Option_e957be88;
let mut t_108: u64;
let mut t_109: u64;
let mut r_172: Tstrata_types_Result_e38d6b4c;
let mut r_177: Tstrata_types_Result_e38d6b4c;
t_96 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db();
t_97 = t_96;
t_99 = 0u64;
t_100 = (x_35.len() as u64);
'l_L_101: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_98: Tstd_Tuple2_059acdc9;
let mut t_102: u8;
let mut r_103: Arc<Vec<Tstrata_kernel_query_plan_Atom>>;
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = x_35[__nm_ix(t_99)].clone();
t_102 = __nm_seq(&*{t_98.f_0}, &*{v_92.f_0.as_str()});
if (t_102) != 0 {
r_103 = { let mut __t = t_97; let __v = t_98.f_1; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
} else {
r_103 = t_97;
}
t_97 = r_103;
t_99 = (t_99).wrapping_add(1u64);
}
x_104 = t_97;
t_105 = __nm_cf22da2df691ccc87();
t_106 = t_105;
t_108 = 0u64;
t_109 = (x_104.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_107: Tstrata_kernel_query_plan_Atom;
let mut r_117: Tstd_Option_e957be88;
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = x_104[__nm_ix(t_108)].clone();
{ let __nm_s = t_106.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
let mut r_115: Tstd_Option_e957be88;
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
let mut v_111: Tstrata_kernel_query_plan_Operand;
v_111 = __f0;
r_115 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(v_111)) };
}
_ => {
r_115 = __nm_cf22da2df691ccc87();
}
}
}
r_117 = r_115;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
r_117 = t_106;
}
_ => {
__nm_trap();
}
}
}
t_106 = r_117;
t_108 = (t_108).wrapping_add(1u64);
}
{ let __nm_s = t_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
let mut t_118: Tstd_Option_d8ae6517;
let mut t_119: Tstd_Option_d8ae6517;
let mut t_121: u64;
let mut t_122: u64;
let mut r_166: Tstrata_types_Result_e38d6b4c;
t_118 = __nm_c81b90d32d0bbff26();
t_119 = t_118;
t_121 = 0u64;
t_122 = (x_104.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_120: Tstrata_kernel_query_plan_Atom;
let mut r_130: Tstd_Option_d8ae6517;
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = x_104[__nm_ix(t_121)].clone();
{ let __nm_s = t_119.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8ae6517::C0 => {
let mut r_128: Tstd_Option_d8ae6517;
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
let mut v_125: Tstrata_kernel_query_plan_Probe;
v_125 = __f0;
r_128 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C1(v_125)) };
}
_ => {
r_128 = __nm_c81b90d32d0bbff26();
}
}
}
r_130 = r_128;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
r_130 = t_119;
}
_ => {
__nm_trap();
}
}
}
t_119 = r_130;
t_121 = (t_121).wrapping_add(1u64);
}
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d8ae6517::C0 => {
let mut t_131: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_132: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_134: u64;
let mut t_135: u64;
let mut x_143: Arc<Vec<Tstd_Tuple2_3e60253a>>;
let mut t_144: Big;
let mut t_145: Big;
let mut t_146: u8;
let mut r_161: Tstrata_types_Result_e38d6b4c;
t_131 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c();
t_132 = t_131;
t_134 = 0u64;
t_135 = (x_104.len() as u64);
'l_L_136: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
let mut t_133: Tstrata_kernel_query_plan_Atom;
let mut r_142: Arc<Vec<Tstd_Tuple2_3e60253a>>;
if ((((t_134) >= (t_135)) as u8)) != 0 {
break 'l_L_136;
} else {
}
t_133 = x_104[__nm_ix(t_134)].clone();
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
let mut v_139: Tstrata_types_CmpOp;
let mut v_140: Tstrata_kernel_query_plan_Operand;
let mut t_141: Tstd_Tuple2_3e60253a;
v_139 = __f0;
v_140 = __f1;
t_141 = Tstd_Tuple2_3e60253a { f_0: v_139, f_1: v_140 };
r_142 = { let mut __t = t_132; let __v = t_141; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
r_142 = t_132;
}
}
}
t_132 = r_142;
t_134 = (t_134).wrapping_add(1u64);
}
x_143 = t_132;
t_144 = __nm_bofu((((x_143.len() as u64)) as u128));
t_145 = Big::S(0i64);
t_146 = __nm_beq(t_144, t_145);
if (t_146) != 0 {
let mut t_147: Arc<String>;
let mut t_148: Arc<String>;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
t_147 = __nm_cat(__nm_t9f017a9d645012c2(), &*{v_92.f_0.as_str()});
t_148 = __nm_cat(t_147, &*{", but its filter has no condition on "});
t_149 = __nm_cat(t_148, &*{v_92.f_0});
t_150 = __nm_cat(t_149, &*{" at its top level, and an index serves the field it orders by"});
r_161 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_150)) };
} else {
let mut t_151: Tstrata_types_FieldType;
let mut t_152: u8;
let mut t_153: u8;
let mut r_160: Tstrata_types_Result_e38d6b4c;
t_151 = v_95.f_1.f_2;
t_152 = k_strata_kernel_query_plan_rangeable_fa804c60(t_151);
t_153 = ((t_152) ^ (1u8));
if (t_153) != 0 {
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
t_154 = __nm_cat(__nm_t806cee69beaf2805(), &*{v_92.f_0});
t_155 = __nm_cat(t_154, &*{" with <, <=, > or >=, and the index orders only integer and time fields (text longer than 240 bytes has no index key, and references and truth values have no order)"});
r_160 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_155)) };
} else {
let mut t_156: Tstrata_kernel_query_plan_Probe;
let mut t_157: Tstrata_kernel_query_plan_PlanOrder;
let mut t_158: Tstrata_kernel_query_plan_IndexPlan;
let mut t_159: Tstrata_kernel_query_plan_QueryPlan;
t_156 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C3(x_143)) };
t_157 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_92.f_1)) };
t_158 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_95.f_0, f_1: t_156, f_2: t_157 };
t_159 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_158)) };
r_160 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_159)) };
}
r_161 = r_160;
}
r_166 = r_161;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
let mut v_162: Tstrata_kernel_query_plan_Probe;
let mut t_163: Tstrata_kernel_query_plan_PlanOrder;
let mut t_164: Tstrata_kernel_query_plan_IndexPlan;
let mut t_165: Tstrata_kernel_query_plan_QueryPlan;
v_162 = __f0;
t_163 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_92.f_1)) };
t_164 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_95.f_0, f_1: v_162, f_2: t_163 };
t_165 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_164)) };
r_166 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_165)) };
}
_ => {
__nm_trap();
}
}
}
r_172 = r_166;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
let mut v_167: Tstrata_kernel_query_plan_Operand;
let mut t_168: Tstrata_kernel_query_plan_Probe;
let mut t_169: Tstrata_kernel_query_plan_PlanOrder;
let mut t_170: Tstrata_kernel_query_plan_IndexPlan;
let mut t_171: Tstrata_kernel_query_plan_QueryPlan;
v_167 = __f0;
t_168 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_167)) };
t_169 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_92.f_1)) };
t_170 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_95.f_0, f_1: t_168, f_2: t_169 };
t_171 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_170)) };
r_172 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_171)) };
}
_ => {
__nm_trap();
}
}
}
r_177 = r_172;
return r_177;
}

pub fn k_strata_kernel_query_plan_rangeable_fa804c60(mut a0: Tstrata_types_FieldType) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
_ => {
r_6 = 0u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_query_plan_scalar_669f4979(mut a0: Tstrata_types_Value) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
r_6 = 0u8;
}
_ => {
r_6 = 1u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_types_Check>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_QueryId>>;
let mut t_2: Arc<Vec<Tstrata_types_QueryId>>;
let mut t_4: u64;
let mut t_5: u64;
let mut x_100: Tstd_Set_c7d60269;
let mut t_101: Arc<Vec<Tstd_Tuple2_81d8a9a3>>;
let mut t_102: Arc<Vec<Tstrata_types_Check>>;
let mut t_103: Arc<Vec<Tstrata_types_Check>>;
let mut t_105: u64;
let mut t_106: u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a2.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.query_plan.scan_warnings");
let mut t_3: Tstrata_types_SchemaChange;
let mut r_99: Arc<Vec<Tstrata_types_QueryId>>;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a2[__nm_ix(t_4)].clone();
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut v_30: Tstrata_types_QueryDef;
v_30 = __f0;
r_99 = { let mut __t = t_2; let __v = v_30.f_0; __nm_push("strata.kernel.query_plan.scan_warnings", &mut __t, __v); __t };
}
_ => {
r_99 = t_2;
}
}
}
t_2 = r_99;
t_4 = (t_4).wrapping_add(1u64);
}
x_100 = k_std_set_of_array_10c7edea_u(t_0, t_2);
t_101 = k_std_map_entries_0d6dd72b(a1.f_8.clone());
t_102 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9();
t_103 = t_102;
t_105 = 0u64;
t_106 = (t_101.len() as u64);
'l_L_107: loop {
__nm_tick("strata.kernel.query_plan.scan_warnings");
let mut t_104: Tstd_Tuple2_81d8a9a3;
let mut x_108: Tstrata_kernel_query_plan_QueryPlan;
let mut r_139: Arc<Vec<Tstrata_types_Check>>;
if ((((t_105) >= (t_106)) as u8)) != 0 {
break 'l_L_107;
} else {
}
t_104 = t_101[__nm_ix(t_105)].clone();
x_108 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a1.clone(), t_104.f_1.clone());
{ let __nm_s = x_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
let mut v_110: Arc<String>;
let mut t_111: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_112: u8;
let mut t_113: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_114: Tstd_Option_deb6976a;
let mut r_117: u8;
let mut t_118: u8;
let mut t_119: u8;
let mut r_138: Arc<Vec<Tstrata_types_Check>>;
v_110 = __f0;
t_111 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_112 = k_std_set_has_75815149_u(t_111, x_100.clone(), t_104.f_0.clone());
t_113 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_114 = k_std_map_get_44a7418e_u(t_113, a0.f_8.clone(), t_104.f_0.clone());
{ let __nm_s = t_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_117 = 0u8;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_115: Tstrata_types_QueryDef;
let mut t_116: Tstrata_kernel_query_plan_QueryPlan;
v_115 = __f0;
t_116 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), v_115);
r_117 = k_strata_kernel_query_plan_QueryPlan_is_sc_086c9319(t_116);
}
_ => {
__nm_trap();
}
}
}
t_118 = ((r_117) ^ (1u8));
t_119 = ((t_112) | (t_118));
if (t_119) != 0 {
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Tstrata_types_ObjectTypeId;
let mut t_124: u32;
let mut t_125: Big;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Tstrata_types_Check;
t_120 = t_104.f_0.f_0.clone();
t_121 = __nm_cat(__nm_t80934eedf1360555(), &*{t_120});
t_122 = t_104.f_0.f_0;
t_123 = t_104.f_1.f_1.clone();
t_124 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_125 = __nm_bofu(((t_124) as u128));
t_126 = __nm_bdec(t_125);
t_127 = k_strata_kernel_query_plan_plan_hint_8300d443_u(a1.clone(), t_104.f_1);
t_128 = __nm_cat(__nm_t232c51d73c52db17(), &*{t_127});
t_129 = __nm_cat(v_110, &*{t_128});
t_130 = __nm_cat(__nm_t9499e54430d09af9(), &*{t_129});
t_131 = __nm_cat(t_126, &*{t_130});
t_132 = __nm_cat(__nm_ta6549d05bfb6bd65(), &*{t_131});
t_133 = __nm_cat(t_123.f_0, &*{t_132});
t_134 = __nm_cat(__nm_t3f0e22433495d1bd(), &*{t_133});
t_135 = __nm_cat(t_122, &*{t_134});
t_136 = __nm_cat(__nm_te13a7e3835772fac(), &*{t_135});
t_137 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_121, t_136);
r_138 = { let mut __t = t_103; let __v = t_137; __nm_push("strata.kernel.query_plan.scan_warnings", &mut __t, __v); __t };
} else {
r_138 = t_103;
}
r_139 = r_138;
}
_ => {
r_139 = t_103;
}
}
}
t_103 = r_139;
t_105 = (t_105).wrapping_add(1u64);
}
return t_103;
}

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195__nm_init() -> Arc<Vec<Tstrata_types_QueryId>> {
return Arc::new(Vec::<Tstrata_types_QueryId>::new());
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195() -> Arc<Vec<Tstrata_types_QueryId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195, k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195__nm_init)) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9, k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9__nm_init)) }

struct __nm_Ks {
__nm_c053eefea213274eb: std::cell::RefCell<Option<Tstrata_types_Value>>,
__nm_c079952335442a15b: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c07b762fdbf955e21: std::cell::RefCell<Option<Tstrata_kernel_query_plan_FilterAccess>>,
__nm_c12b78aca4344a45f: std::cell::RefCell<Option<Tstd_Option_c822ccc5>>,
__nm_c1cb97e7aea4839a7: std::cell::RefCell<Option<Tstd_Option_28e54c83>>,
__nm_c39be7b67c33bbd00: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c4d585f84faff0289: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c4dc67e8346867aff: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c52335b5669129a32: std::cell::RefCell<Option<Tstd_Option_6916384a>>,
__nm_c5581865b997b95ce: std::cell::RefCell<Option<Tstrata_kernel_query_plan_QueryPlan>>,
__nm_c7d1774057dc9d0a6: std::cell::RefCell<Option<Tstrata_kernel_query_plan_FilterAccess>>,
__nm_c81b90d32d0bbff26: std::cell::RefCell<Option<Tstd_Option_d8ae6517>>,
__nm_c8980303cc5222626: std::cell::RefCell<Option<Tstrata_types_Expr>>,
__nm_c89ca33b24182fe79: std::cell::RefCell<Option<Tstd_Option_4d2b4fbd>>,
__nm_c948c4bcc47824dab: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_c9d373b63f6c42c90: std::cell::RefCell<Option<Tstd_Option_cd91190e>>,
__nm_ca05056f23871c564: std::cell::RefCell<Option<Tstd_Option_51a4190c>>,
__nm_ccf7bdee992812be3: std::cell::RefCell<Option<Tstrata_kernel_query_plan_Operand>>,
__nm_cd73a0f4de3d891cc: std::cell::RefCell<Option<Tstrata_types_Expr>>,
__nm_cd97ee056c543aca5: std::cell::RefCell<Option<Tstrata_types_CmpOp>>,
__nm_ce452cf717c83a965: std::cell::RefCell<Option<Tstrata_kernel_query_plan_PlanOrder>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_cf22da2df691ccc87: std::cell::RefCell<Option<Tstd_Option_e957be88>>,
__nm_cfd7a0b61ec6c5d34: std::cell::RefCell<Option<Tstd_Option_b0897ed0>>,
__nm_t10b3212b4a8b8e4b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t232c51d73c52db17: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2b06a397736a6827: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3ac51cf7309f356e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3f0e22433495d1bd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4539b6b32416426e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4a083b85c2f932cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5903b5e6bc15b8ed: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6a1db77760887d20: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6a6e9f79ab2f109a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6bb5503a21e16070: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6ff621dbdc720f9a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t71d191587f248ff5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7d088546e4384d00: std::cell::RefCell<Option<Arc<String>>>,
__nm_t806cee69beaf2805: std::cell::RefCell<Option<Arc<String>>>,
__nm_t80934eedf1360555: std::cell::RefCell<Option<Arc<String>>>,
__nm_t871d51c0287bd553: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9499e54430d09af9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9ae148c12cb7e34d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9da0d72fcbfcf519: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9f017a9d645012c2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9fc180af8cfd53c8: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta45055dd782b6bf5: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta6549d05bfb6bd65: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb1f55019edfbfc76: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc490a2243ff5a703: std::cell::RefCell<Option<Arc<String>>>,
__nm_tda199bfacab9eaf2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tde17a19a338f845f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdecd1579a174b819: std::cell::RefCell<Option<Arc<String>>>,
__nm_te13a7e3835772fac: std::cell::RefCell<Option<Arc<String>>>,
__nm_te624daf3a98cbb7d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te951750f2c5ba3b7: std::cell::RefCell<Option<Arc<String>>>,
__nm_tebbfb4da171f9805: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf70a09c2b56fff15: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_059acdc9>>>>,
k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612: std::cell::RefCell<Option<Tstd_Option_6916384a>>,
k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Value>>>>,
k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Expr>>>>,
k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86: std::cell::RefCell<Option<Tstd_Option_6916384a>>,
k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d: std::cell::RefCell<Option<Tstd_Option_e957be88>>,
k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3: std::cell::RefCell<Option<Tstd_Option_c822ccc5>>,
k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_OrderKey>>>>,
k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_059acdc9>>>>,
k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Expr>>>>,
k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_OrderKey>>>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_3e60253a>>>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912: std::cell::RefCell<Option<Tstrata_kernel_query_plan_QueryPlan>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Expr>>>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_059acdc9>>>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435: std::cell::RefCell<Option<Tstrata_kernel_query_plan_QueryPlan>>,
k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_query_plan_Atom>>>>,
k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_QueryId>>>>,
k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c053eefea213274eb: std::cell::RefCell::new(None), __nm_c079952335442a15b: std::cell::RefCell::new(None), __nm_c07b762fdbf955e21: std::cell::RefCell::new(None), __nm_c12b78aca4344a45f: std::cell::RefCell::new(None), __nm_c1cb97e7aea4839a7: std::cell::RefCell::new(None), __nm_c39be7b67c33bbd00: std::cell::RefCell::new(None), __nm_c4d585f84faff0289: std::cell::RefCell::new(None), __nm_c4dc67e8346867aff: std::cell::RefCell::new(None), __nm_c52335b5669129a32: std::cell::RefCell::new(None), __nm_c5581865b997b95ce: std::cell::RefCell::new(None), __nm_c7d1774057dc9d0a6: std::cell::RefCell::new(None), __nm_c81b90d32d0bbff26: std::cell::RefCell::new(None), __nm_c8980303cc5222626: std::cell::RefCell::new(None), __nm_c89ca33b24182fe79: std::cell::RefCell::new(None), __nm_c948c4bcc47824dab: std::cell::RefCell::new(None), __nm_c9d373b63f6c42c90: std::cell::RefCell::new(None), __nm_ca05056f23871c564: std::cell::RefCell::new(None), __nm_ccf7bdee992812be3: std::cell::RefCell::new(None), __nm_cd73a0f4de3d891cc: std::cell::RefCell::new(None), __nm_cd97ee056c543aca5: std::cell::RefCell::new(None), __nm_ce452cf717c83a965: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_cf22da2df691ccc87: std::cell::RefCell::new(None), __nm_cfd7a0b61ec6c5d34: std::cell::RefCell::new(None), __nm_t10b3212b4a8b8e4b: std::cell::RefCell::new(None), __nm_t232c51d73c52db17: std::cell::RefCell::new(None), __nm_t2b06a397736a6827: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t3ac51cf7309f356e: std::cell::RefCell::new(None), __nm_t3f0e22433495d1bd: std::cell::RefCell::new(None), __nm_t4539b6b32416426e: std::cell::RefCell::new(None), __nm_t4a083b85c2f932cb: std::cell::RefCell::new(None), __nm_t5903b5e6bc15b8ed: std::cell::RefCell::new(None), __nm_t6a1db77760887d20: std::cell::RefCell::new(None), __nm_t6a6e9f79ab2f109a: std::cell::RefCell::new(None), __nm_t6bb5503a21e16070: std::cell::RefCell::new(None), __nm_t6ff621dbdc720f9a: std::cell::RefCell::new(None), __nm_t71d191587f248ff5: std::cell::RefCell::new(None), __nm_t7d088546e4384d00: std::cell::RefCell::new(None), __nm_t806cee69beaf2805: std::cell::RefCell::new(None), __nm_t80934eedf1360555: std::cell::RefCell::new(None), __nm_t871d51c0287bd553: std::cell::RefCell::new(None), __nm_t9499e54430d09af9: std::cell::RefCell::new(None), __nm_t9ae148c12cb7e34d: std::cell::RefCell::new(None), __nm_t9da0d72fcbfcf519: std::cell::RefCell::new(None), __nm_t9f017a9d645012c2: std::cell::RefCell::new(None), __nm_t9fc180af8cfd53c8: std::cell::RefCell::new(None), __nm_ta45055dd782b6bf5: std::cell::RefCell::new(None), __nm_ta6549d05bfb6bd65: std::cell::RefCell::new(None), __nm_tb1f55019edfbfc76: std::cell::RefCell::new(None), __nm_tc490a2243ff5a703: std::cell::RefCell::new(None), __nm_tda199bfacab9eaf2: std::cell::RefCell::new(None), __nm_tde17a19a338f845f: std::cell::RefCell::new(None), __nm_tdecd1579a174b819: std::cell::RefCell::new(None), __nm_te13a7e3835772fac: std::cell::RefCell::new(None), __nm_te624daf3a98cbb7d: std::cell::RefCell::new(None), __nm_te951750f2c5ba3b7: std::cell::RefCell::new(None), __nm_tebbfb4da171f9805: std::cell::RefCell::new(None), __nm_tf70a09c2b56fff15: std::cell::RefCell::new(None), k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66: std::cell::RefCell::new(None), k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612: std::cell::RefCell::new(None), k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596: std::cell::RefCell::new(None), k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720: std::cell::RefCell::new(None), k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86: std::cell::RefCell::new(None), k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d: std::cell::RefCell::new(None), k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3: std::cell::RefCell::new(None), k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435: std::cell::RefCell::new(None), k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db: std::cell::RefCell::new(None), k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195: std::cell::RefCell::new(None), k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c053eefea213274eb() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.__nm_c053eefea213274eb, || Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }
#[inline]
fn __nm_c079952335442a15b() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c079952335442a15b, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) })) }
#[inline]
fn __nm_c07b762fdbf955e21() -> Tstrata_kernel_query_plan_FilterAccess { __NM_KS.with(|k| __nm_kget(&k.__nm_c07b762fdbf955e21, || Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C1) })) }
#[inline]
fn __nm_c12b78aca4344a45f() -> Tstd_Option_c822ccc5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c12b78aca4344a45f, || Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) })) }
#[inline]
fn __nm_c1cb97e7aea4839a7() -> Tstd_Option_28e54c83 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1cb97e7aea4839a7, || Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) })) }
#[inline]
fn __nm_c39be7b67c33bbd00() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c39be7b67c33bbd00, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) })) }
#[inline]
fn __nm_c4d585f84faff0289() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c4d585f84faff0289, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) })) }
#[inline]
fn __nm_c4dc67e8346867aff() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c4dc67e8346867aff, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) })) }
#[inline]
fn __nm_c52335b5669129a32() -> Tstd_Option_6916384a { __NM_KS.with(|k| __nm_kget(&k.__nm_c52335b5669129a32, || Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) })) }
#[inline]
fn __nm_c5581865b997b95ce() -> Tstrata_kernel_query_plan_QueryPlan { __NM_KS.with(|k| __nm_kget(&k.__nm_c5581865b997b95ce, || Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) })) }
#[inline]
fn __nm_c7d1774057dc9d0a6() -> Tstrata_kernel_query_plan_FilterAccess { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d1774057dc9d0a6, || Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) })) }
#[inline]
fn __nm_c81b90d32d0bbff26() -> Tstd_Option_d8ae6517 { __NM_KS.with(|k| __nm_kget(&k.__nm_c81b90d32d0bbff26, || Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) })) }
#[inline]
fn __nm_c8980303cc5222626() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.__nm_c8980303cc5222626, || Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) })) }
#[inline]
fn __nm_c89ca33b24182fe79() -> Tstd_Option_4d2b4fbd { __NM_KS.with(|k| __nm_kget(&k.__nm_c89ca33b24182fe79, || Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) })) }
#[inline]
fn __nm_c948c4bcc47824dab() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_c948c4bcc47824dab, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) })) }
#[inline]
fn __nm_c9d373b63f6c42c90() -> Tstd_Option_cd91190e { __NM_KS.with(|k| __nm_kget(&k.__nm_c9d373b63f6c42c90, || Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) })) }
#[inline]
fn __nm_ca05056f23871c564() -> Tstd_Option_51a4190c { __NM_KS.with(|k| __nm_kget(&k.__nm_ca05056f23871c564, || Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) })) }
#[inline]
fn __nm_ccf7bdee992812be3() -> Tstrata_kernel_query_plan_Operand { __NM_KS.with(|k| __nm_kget(&k.__nm_ccf7bdee992812be3, || Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C2) })) }
#[inline]
fn __nm_cd73a0f4de3d891cc() -> Tstrata_types_Expr { __NM_KS.with(|k| __nm_kget(&k.__nm_cd73a0f4de3d891cc, || Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) })) }
#[inline]
fn __nm_cd97ee056c543aca5() -> Tstrata_types_CmpOp { __NM_KS.with(|k| __nm_kget(&k.__nm_cd97ee056c543aca5, || Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) })) }
#[inline]
fn __nm_ce452cf717c83a965() -> Tstrata_kernel_query_plan_PlanOrder { __NM_KS.with(|k| __nm_kget(&k.__nm_ce452cf717c83a965, || Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_cf22da2df691ccc87() -> Tstd_Option_e957be88 { __NM_KS.with(|k| __nm_kget(&k.__nm_cf22da2df691ccc87, || Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) })) }
#[inline]
fn __nm_cfd7a0b61ec6c5d34() -> Tstd_Option_b0897ed0 { __NM_KS.with(|k| __nm_kget(&k.__nm_cfd7a0b61ec6c5d34, || Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C0) })) }
#[inline]
fn __nm_t10b3212b4a8b8e4b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t10b3212b4a8b8e4b, || Arc::new(String::from("the index of ")))) }
#[inline]
fn __nm_t232c51d73c52db17() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t232c51d73c52db17, || Arc::new(String::from(". To serve it from an index: ")))) }
#[inline]
fn __nm_t2b06a397736a6827() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2b06a397736a6827, || Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level on another field, which a pair index (field, ")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t3ac51cf7309f356e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3ac51cf7309f356e, || Arc::new(String::from("a scan")))) }
#[inline]
fn __nm_t3f0e22433495d1bd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3f0e22433495d1bd, || Arc::new(String::from(" is served by a scan of ")))) }
#[inline]
fn __nm_t4539b6b32416426e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4539b6b32416426e, || Arc::new(String::from(" is not a field of ")))) }
#[inline]
fn __nm_t4a083b85c2f932cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4a083b85c2f932cb, || Arc::new(String::from("$")))) }
#[inline]
fn __nm_t5903b5e6bc15b8ed() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5903b5e6bc15b8ed, || Arc::new(String::from(", ")))) }
#[inline]
fn __nm_t6a1db77760887d20() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6a1db77760887d20, || Arc::new(String::from("ordering by the record id ascending would let ")))) }
#[inline]
fn __nm_t6a6e9f79ab2f109a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6a6e9f79ab2f109a, || Arc::new(String::from("ordering by ")))) }
#[inline]
fn __nm_t6bb5503a21e16070() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6bb5503a21e16070, || Arc::new(String::from("$created_at")))) }
#[inline]
fn __nm_t6ff621dbdc720f9a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6ff621dbdc720f9a, || Arc::new(String::from("it orders by more than one key, and an index serves an order by one field or by the record id")))) }
#[inline]
fn __nm_t71d191587f248ff5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t71d191587f248ff5, || Arc::new(String::from("removing the read condition of ")))) }
#[inline]
fn __nm_t7d088546e4384d00() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7d088546e4384d00, || Arc::new(String::from("it orders by the record id descending, and an index serves the id ascending")))) }
#[inline]
fn __nm_t806cee69beaf2805() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t806cee69beaf2805, || Arc::new(String::from("it compares ")))) }
#[inline]
fn __nm_t80934eedf1360555() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t80934eedf1360555, || Arc::new(String::from("query-plan:")))) }
#[inline]
fn __nm_t871d51c0287bd553() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t871d51c0287bd553, || Arc::new(String::from("ordering by $created_at")))) }
#[inline]
fn __nm_t9499e54430d09af9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9499e54430d09af9, || Arc::new(String::from(" records, because ")))) }
#[inline]
fn __nm_t9ae148c12cb7e34d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9ae148c12cb7e34d, || Arc::new(String::from(" descending")))) }
#[inline]
fn __nm_t9da0d72fcbfcf519() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9da0d72fcbfcf519, || Arc::new(String::from("the pair index (")))) }
#[inline]
fn __nm_t9f017a9d645012c2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9f017a9d645012c2, || Arc::new(String::from("it orders by ")))) }
#[inline]
fn __nm_t9fc180af8cfd53c8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9fc180af8cfd53c8, || Arc::new(String::from("no single change was found; the pair index (")))) }
#[inline]
fn __nm_ta45055dd782b6bf5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta45055dd782b6bf5, || Arc::new(String::from(") serves it: ")))) }
#[inline]
fn __nm_ta6549d05bfb6bd65() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta6549d05bfb6bd65, || Arc::new(String::from(", which reads every record of the type and is refused above ")))) }
#[inline]
fn __nm_tb1f55019edfbfc76() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb1f55019edfbfc76, || Arc::new(String::from("no single change was found; an index serves a top-level condition `field == value` or `field in list` on a field without a read condition, ordered by nothing, by the record id, by that field, or by an integer or time field, $created_at or $updated_at")))) }
#[inline]
fn __nm_tc490a2243ff5a703() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc490a2243ff5a703, || Arc::new(String::from("no single change was found")))) }
#[inline]
fn __nm_tda199bfacab9eaf2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tda199bfacab9eaf2, || Arc::new(String::from(" is not an integer or time field, and the pair index orders only integers and times (text longer than ")))) }
#[inline]
fn __nm_tde17a19a338f845f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tde17a19a338f845f, || Arc::new(String::from("no pair index (field, ")))) }
#[inline]
fn __nm_tdecd1579a174b819() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdecd1579a174b819, || Arc::new(String::from("$id")))) }
#[inline]
fn __nm_te13a7e3835772fac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te13a7e3835772fac, || Arc::new(String::from("warning: query ")))) }
#[inline]
fn __nm_te624daf3a98cbb7d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te624daf3a98cbb7d, || Arc::new(String::from(") cannot serve it: ")))) }
#[inline]
fn __nm_te951750f2c5ba3b7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te951750f2c5ba3b7, || Arc::new(String::from("it has no filter and orders by ")))) }
#[inline]
fn __nm_tebbfb4da171f9805() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tebbfb4da171f9805, || Arc::new(String::from("a window of the type in record id order")))) }
#[inline]
fn __nm_tf70a09c2b56fff15() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf70a09c2b56fff15, || Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level, which is what an index serves in record id order")))) }

