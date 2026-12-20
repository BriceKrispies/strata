#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc::*;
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
use nmkp_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_4d2b4fbd {
C0,
C1(Tstrata_kernel_query_plan_QueryPlan),
}
#[derive(Clone)]
pub struct Tstd_Option_4d2b4fbd { pub v: Arc<__nm_Tstd_Option_4d2b4fbd> }

impl Tstd_Option_4d2b4fbd {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) } }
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
pub fn __nm_zero() -> Self { Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) } }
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
pub fn __nm_zero() -> Self { Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) } }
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
pub fn __nm_zero() -> Self { Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) } }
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
pub fn __nm_zero() -> Self { Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) } }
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
pub fn __nm_zero() -> Self { Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) } }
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
let mut v_0: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut r_2: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_2 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_0 = __f0;
r_2 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_1 = __f0;
r_2 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_51a4190c {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_18: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut x_19: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_20: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_21: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_22: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_23: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_24: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_25: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_26: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_27: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_28: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_29: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_30: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_31: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_32: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_35: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut x_36: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut t_37: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_38: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_39: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_40: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_41: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_42: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_43: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_44: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_45: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_46: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_47: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_48: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_49: Arc<String> = Arc::new(String::new());
let mut r_50: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_51: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_55: Arc<String> = Arc::new(String::new());
let mut v_56: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_57: u8 = 0u8;
let mut v_58: i64 = 0i64;
let mut v_59: Arc<String> = Arc::new(String::new());
let mut v_60: i64 = 0i64;
let mut v_61: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_62: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_71: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut x_72: u8 = 0u8;
let mut t_73: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_74: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_75: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_76: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_77: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_78: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut v_80: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_81: Arc<String> = Arc::new(String::new());
let mut v_82: Arc<String> = Arc::new(String::new());
let mut v_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_85: u8 = 0u8;
let mut t_86: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_87: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_88: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_89: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_90: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_93: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_126: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_127: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_139: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_141: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_145: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_146: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_147: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_149: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_150: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_151: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_155: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C4 => {
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C5 => {
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
x_14 = k_strata_kernel_query_plan_field_of_55b3a04b(v_12.clone());
x_15 = k_strata_kernel_query_plan_field_of_55b3a04b(v_13.clone());
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_12, a1);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
r_31 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_18 = __f0;
x_19 = k_strata_kernel_query_plan_flip_d1a56db3(v_11);
{ let __nm_s = x_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_20 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_18)) };
t_21 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_20 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_21)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_30 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_CmpOp::C2 => {
t_22 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_23 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_22 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_23)) };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_24 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_25 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_24 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_25)) };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_26 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_27 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_26 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_27)) };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_28 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_19, v_18)) };
t_29 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_28 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_29)) };
}
_ => {
__nm_trap();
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
v_33 = __f0;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_34 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_13, a1);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
r_48 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_35 = __f0;
x_36 = v_11;
{ let __nm_s = x_36.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_37 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_35)) };
t_38 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_37 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_38)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_47 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_CmpOp::C2 => {
t_39 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_40 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_39 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_40)) };
}
__nm_Tstrata_types_CmpOp::C3 => {
t_41 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_42 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_41 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_42)) };
}
__nm_Tstrata_types_CmpOp::C4 => {
t_43 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_44 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_43 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_44)) };
}
__nm_Tstrata_types_CmpOp::C5 => {
t_45 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C2(x_36, v_35)) };
t_46 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_45 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_46)) };
}
_ => {
__nm_trap();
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
v_49 = __f0;
r_50 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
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
v_52 = __f0;
v_53 = __f1;
x_54 = k_strata_kernel_query_plan_field_of_55b3a04b(v_52);
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_127 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_56 = __f0;
{ let __nm_s = v_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_57 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_58 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_59 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_60 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_61 = __f0;
r_77 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_62 = __f0;
t_71 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_72 = k_std_array_all_5c74c297_u(t_71, v_62.clone());
if (x_72) != 0 {
t_73 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C1(v_62)) };
t_74 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_73)) };
t_75 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_74 };
r_76 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_75)) };
} else {
r_76 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_126 = r_77;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_78 = __f0;
v_79 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_80 = __f0;
v_81 = __f1;
v_82 = __f2;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_83 = __f0;
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = k_std_set_has_d3ea80de_u(t_84, a1.f_3, v_83.clone());
if (t_85) != 0 {
t_86 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C2(v_83)) };
t_87 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_86)) };
t_88 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_87 };
r_89 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_88)) };
} else {
r_89 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
r_126 = r_89;
}
__nm_Tstrata_types_Expr::C4 => {
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C5 => {
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_90 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_91 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_92 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_93 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_94 = __f0;
v_95 = __f1;
v_96 = __f2;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_97 = __f0;
v_98 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_99 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_100 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_101 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_102 = __f0;
v_103 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_104 = __f0;
v_105 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_106 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_107 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_108 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_109 = __f0;
v_110 = __f1;
v_111 = __f2;
v_112 = __f3;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_113 = __f0;
v_114 = __f1;
v_115 = __f2;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_116 = __f0;
v_117 = __f1;
v_118 = __f2;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_119 = __f0;
v_120 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_121 = __f0;
v_122 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_123 = __f0;
v_124 = __f1;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_125 = __f0;
r_126 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
_ => {
__nm_trap();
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
__nm_Tstrata_types_Expr::C12(__f0) => {
v_128 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_129 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_130 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_131 = __f0;
v_132 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_133 = __f0;
v_134 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_135 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_136 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_137 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_142 = __f0;
v_143 = __f1;
v_144 = __f2;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_145 = __f0;
v_146 = __f1;
v_147 = __f2;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_148 = __f0;
v_149 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_150 = __f0;
v_151 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_152 = __f0;
v_153 = __f1;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_154 = __f0;
r_155 = k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9();
}
_ => {
__nm_trap();
}
}
}
return r_155;
}

fn k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9__nm_init() -> Tstd_Option_51a4190c {
return Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9() -> Tstd_Option_51a4190c { __nm_konst(4025478372946972208u64, "k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9", k_strata_kernel_query_plan_atom_of_85006c19_u_kffc6d4c9__nm_init) }

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(mut a0: Tstrata_types_Value) -> u8 {
let mut v_64: u8 = 0u8;
let mut v_65: i64 = 0i64;
let mut v_66: Arc<String> = Arc::new(String::new());
let mut v_67: i64 = 0i64;
let mut v_68: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_70: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_64 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_65 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_66 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_67 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_68 = __f0;
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_69 = __f0;
r_70 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_70;
}

pub fn k_strata_kernel_query_plan_conjuncts_99d2e686_u(mut a0: Tstrata_types_Expr, mut a1: Arc<Vec<Tstrata_types_Expr>>) -> Arc<Vec<Tstrata_types_Expr>> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_2: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut v_23: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_29: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_59: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_74: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(v_0)) };
r_74 = { let mut __t = a1; let __v = t_1; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_74 = { let mut __t = a1; let __v = t_4; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_5, v_6, v_7)) };
r_74 = { let mut __t = a1; let __v = t_8; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0;
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_9)) };
r_74 = { let mut __t = a1; let __v = t_10; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C4 => {
t_11 = k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5();
r_74 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C5 => {
t_12 = k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93();
r_74 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_13 = __f0;
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_13)) };
r_74 = { let mut __t = a1; let __v = t_14; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_15 = __f0;
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_15)) };
r_74 = { let mut __t = a1; let __v = t_16; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_17 = __f0;
t_18 = a1;
t_20 = 0u64;
t_21 = (v_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.query_plan.conjuncts");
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
v_23 = __f0;
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_23)) };
r_74 = { let mut __t = a1; let __v = t_24; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
t_28 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_25, v_26, v_27)) };
r_74 = { let mut __t = a1; let __v = t_28; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_29 = __f0;
v_30 = __f1;
t_31 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_29, v_30)) };
r_74 = { let mut __t = a1; let __v = t_31; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_32 = __f0;
t_33 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_32)) };
r_74 = { let mut __t = a1; let __v = t_33; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_34 = __f0;
t_35 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_34)) };
r_74 = { let mut __t = a1; let __v = t_35; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_36 = __f0;
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_36)) };
r_74 = { let mut __t = a1; let __v = t_37; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_38 = __f0;
v_39 = __f1;
t_40 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_38, v_39)) };
r_74 = { let mut __t = a1; let __v = t_40; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_41 = __f0;
v_42 = __f1;
t_43 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_41, v_42)) };
r_74 = { let mut __t = a1; let __v = t_43; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_44 = __f0;
t_45 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_44)) };
r_74 = { let mut __t = a1; let __v = t_45; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_46 = __f0;
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_46)) };
r_74 = { let mut __t = a1; let __v = t_47; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_48 = __f0;
t_49 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_48)) };
r_74 = { let mut __t = a1; let __v = t_49; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_50 = __f0;
v_51 = __f1;
v_52 = __f2;
v_53 = __f3;
t_54 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_50, v_51, v_52, v_53)) };
r_74 = { let mut __t = a1; let __v = t_54; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_55, v_56, v_57)) };
r_74 = { let mut __t = a1; let __v = t_58; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_59 = __f0;
v_60 = __f1;
v_61 = __f2;
t_62 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_59, v_60, v_61)) };
r_74 = { let mut __t = a1; let __v = t_62; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
t_65 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_63, v_64)) };
r_74 = { let mut __t = a1; let __v = t_65; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_66 = __f0;
v_67 = __f1;
t_68 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_66, v_67)) };
r_74 = { let mut __t = a1; let __v = t_68; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_69 = __f0;
v_70 = __f1;
t_71 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_69, v_70)) };
r_74 = { let mut __t = a1; let __v = t_71; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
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

fn k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
}

pub fn k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93() -> Tstrata_types_Expr { __nm_konst(2718563818354774238u64, "k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93", k_strata_kernel_query_plan_conjuncts_99d2e686_u_k26295e93__nm_init) }

fn k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5__nm_init() -> Tstrata_types_Expr {
return Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) };
}

pub fn k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5() -> Tstrata_types_Expr { __nm_konst(1437164106404316196u64, "k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5", k_strata_kernel_query_plan_conjuncts_99d2e686_u_kc3dbf0b5__nm_init) }

pub fn k_strata_kernel_query_plan_describe_e06a09b4(mut a0: Tstrata_kernel_query_plan_QueryPlan) -> Arc<String> {
let mut v_0: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut v_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<String> = Arc::new(String::new());
let mut v_16: Arc<String> = Arc::new(String::new());
let mut r_17: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_17 = k_strata_kernel_query_plan_describe_e06a09b4_ke406306c();
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_1 = k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a();
t_2 = v_0.f_0.f_0;
r_15 = __nm_cat(t_1, &*{t_2});
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a();
t_5 = v_0.f_0.f_0;
r_15 = __nm_cat(t_4, &*{t_5});
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_6 = __f0;
v_7 = __f1;
t_8 = k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e();
t_9 = v_0.f_0.f_0;
t_10 = k_strata_kernel_query_plan_describe_e06a09b4_k590189e7();
t_11 = k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be();
t_12 = __nm_cat(v_6, &*{t_11});
t_13 = __nm_cat(t_10, &*{t_12});
t_14 = __nm_cat(t_9, &*{t_13});
r_15 = __nm_cat(t_8, &*{t_14});
}
_ => {
__nm_trap();
}
}
}
r_17 = r_15;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_16 = __f0;
r_17 = k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a();
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_query_plan_describe_e06a09b4_k590189e7__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_k590189e7() -> Arc<String> { __nm_konst(8896339365438557352u64, "k_strata_kernel_query_plan_describe_e06a09b4_k590189e7", k_strata_kernel_query_plan_describe_e06a09b4_k590189e7__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e__nm_init() -> Arc<String> {
return Arc::new(String::from("the pair index ("));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e() -> Arc<String> { __nm_konst(1985153807462455671u64, "k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e", k_strata_kernel_query_plan_describe_e06a09b4_k8f60fb4e__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_ke406306c__nm_init() -> Arc<String> {
return Arc::new(String::from("a window of the type in record id order"));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_ke406306c() -> Arc<String> { __nm_konst(18136212870972080563u64, "k_strata_kernel_query_plan_describe_e06a09b4_ke406306c", k_strata_kernel_query_plan_describe_e06a09b4_ke406306c__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be() -> Arc<String> { __nm_konst(3299359712614024965u64, "k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be", k_strata_kernel_query_plan_describe_e06a09b4_keab6f0be__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a__nm_init() -> Arc<String> {
return Arc::new(String::from("the index of "));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a() -> Arc<String> { __nm_konst(2676577758494425416u64, "k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a", k_strata_kernel_query_plan_describe_e06a09b4_kfd83047a__nm_init) }

fn k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a__nm_init() -> Arc<String> {
return Arc::new(String::from("a scan"));
}

pub fn k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a() -> Arc<String> { __nm_konst(12551668445426219117u64, "k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a", k_strata_kernel_query_plan_describe_e06a09b4_kfe70624a__nm_init) }

pub fn k_strata_kernel_query_plan_field_of_55b3a04b(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut v_33: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C4 => {
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C5 => {
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_16 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_17 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_18 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_23 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_24 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_25 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_26 = __f0;
v_27 = __f1;
v_28 = __f2;
v_29 = __f3;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_38 = __f0;
v_39 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_40 = __f0;
v_41 = __f1;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_42 = __f0;
r_43 = k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8();
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

fn k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8() -> Tstd_Option_ac72a09a { __nm_konst(15751179393391096312u64, "k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8", k_strata_kernel_query_plan_field_of_55b3a04b_k617d28f8__nm_init) }

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_FilterAccess {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_13: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_14: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_18: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut v_22: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_23: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_24: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_25: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_26: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_27: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_30: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut v_34: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_35: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_36: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_37: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_38: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_40: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut v_44: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_45: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_46: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_47: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_48: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_50: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut t_51: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut t_52: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut t_56: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_57: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut v_58: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_59: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_60: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_61: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_62: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_63: u8 = 0u8;
let mut t_64: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut v_68: u8 = 0u8;
let mut t_69: u8 = 0u8;
let mut v_70: i64 = 0i64;
let mut t_71: u8 = 0u8;
let mut v_72: Arc<String> = Arc::new(String::new());
let mut t_73: u8 = 0u8;
let mut v_74: i64 = 0i64;
let mut t_75: u8 = 0u8;
let mut v_76: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_77: u8 = 0u8;
let mut v_78: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_79: u8 = 0u8;
let mut r_80: u8 = 0u8;
let mut x_81: u8 = 0u8;
let mut t_82: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_84: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_85: u64 = 0u64;
let mut t_86: u64 = 0u64;
let mut v_88: u8 = 0u8;
let mut v_89: i64 = 0i64;
let mut v_90: Arc<String> = Arc::new(String::new());
let mut v_91: i64 = 0i64;
let mut v_92: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_94: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_95: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_96: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_97: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: u8 = 0u8;
let mut t_101: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_102: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_103: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_104: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_105: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_106: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_107: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_108: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_109: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_110: u8 = 0u8;
let mut t_111: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_112: u64 = 0u64;
let mut t_113: u64 = 0u64;
let mut v_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut v_117: i64 = 0i64;
let mut t_118: u8 = 0u8;
let mut v_119: Arc<String> = Arc::new(String::new());
let mut t_120: u8 = 0u8;
let mut v_121: i64 = 0i64;
let mut t_122: u8 = 0u8;
let mut v_123: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_124: u8 = 0u8;
let mut v_125: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_126: u8 = 0u8;
let mut r_127: u8 = 0u8;
let mut x_128: u8 = 0u8;
let mut t_129: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_130: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_132: u64 = 0u64;
let mut t_133: u64 = 0u64;
let mut v_135: u8 = 0u8;
let mut v_136: i64 = 0i64;
let mut v_137: Arc<String> = Arc::new(String::new());
let mut v_138: i64 = 0i64;
let mut v_139: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_140: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_141: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_142: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_143: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_144: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut t_145: Big = Big::default();
let mut t_146: Big = Big::default();
let mut t_147: u8 = 0u8;
let mut t_148: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_149: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_150: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_151: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_154: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_155: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_156: u8 = 0u8;
let mut v_157: i64 = 0i64;
let mut v_158: Arc<String> = Arc::new(String::new());
let mut v_159: i64 = 0i64;
let mut v_160: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_161: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_162: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_163: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_164: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_165: u8 = 0u8;
let mut t_166: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_167: u64 = 0u64;
let mut t_168: u64 = 0u64;
let mut v_170: u8 = 0u8;
let mut t_171: u8 = 0u8;
let mut v_172: i64 = 0i64;
let mut t_173: u8 = 0u8;
let mut v_174: Arc<String> = Arc::new(String::new());
let mut t_175: u8 = 0u8;
let mut v_176: i64 = 0i64;
let mut t_177: u8 = 0u8;
let mut v_178: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_179: u8 = 0u8;
let mut v_180: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_181: u8 = 0u8;
let mut r_182: u8 = 0u8;
let mut x_183: u8 = 0u8;
let mut t_184: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_185: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_186: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_187: u64 = 0u64;
let mut t_188: u64 = 0u64;
let mut v_190: u8 = 0u8;
let mut v_191: i64 = 0i64;
let mut v_192: Arc<String> = Arc::new(String::new());
let mut v_193: i64 = 0i64;
let mut v_194: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_195: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_196: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_197: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_198: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_199: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: u8 = 0u8;
let mut t_203: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_204: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_205: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_206: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_207: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_208: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_209: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_210: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_211: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_212: Arc<String> = Arc::new(String::new());
let mut r_213: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_214: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_215: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_216: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_217: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_218: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_219: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_219 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kf23e7522();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_72d7be2b_u(t_1, a0.f_1, a1.f_1.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_218 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kf23e7522();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720();
t_5 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_0, t_4);
t_6 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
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
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_15[__nm_ix(t_19)].clone();
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_22 = __f0.clone();
r_26 = { let mut __t = t_17; let __v = t_18; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_23 = __f0.clone();
r_26 = t_17;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_26 = t_17;
}
_ => {
__nm_trap();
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
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = x_15[__nm_ix(t_31)].clone();
{ let __nm_s = t_30.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_34 = __f0.clone();
r_38 = { let mut __t = t_29; let __v = t_30; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_35 = __f0.clone();
r_38 = t_29;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_38 = t_29;
}
_ => {
__nm_trap();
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
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = x_15[__nm_ix(t_41)].clone();
{ let __nm_s = t_40.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_44 = __f0.clone();
r_48 = t_39;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_45 = __f0.clone();
r_48 = { let mut __t = t_39; let __v = t_40; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_48 = t_39;
}
_ => {
__nm_trap();
}
}
}
t_39 = r_48;
t_41 = (t_41).wrapping_add(1u64);
}
x_49 = t_39;
t_50 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k6b0857c9();
t_51 = t_50;
t_53 = 0u64;
t_54 = (x_49.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = x_49[__nm_ix(t_53)].clone();
{ let __nm_s = t_51.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6916384a::C0 => {
t_56 = k_strata_kernel_query_plan_indexable_e8945287_u(v_3.clone(), t_52.f_0);
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_57 = __f0;
{ let __nm_s = t_52.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_58 = __f0;
t_59 = k_strata_kernel_query_plan_operand_value_8b39809b_u(v_58, a2.clone(), a3.clone());
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_105 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_60 = __f0;
t_61 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
x_62 = { let mut __t = t_61; let __v = v_60; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
t_63 = 0u8;
t_65 = 0u64;
t_66 = (x_62.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = x_62[__nm_ix(t_65)].clone();
if (t_63) != 0 {
r_80 = 1u8;
} else {
{ let __nm_s = t_64.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_79 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_68 = __f0.clone();
t_69 = k_strata_kernel_query_plan_keyable_0352fa7a(t_64);
r_79 = ((t_69) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_70 = __f0.clone();
t_71 = k_strata_kernel_query_plan_keyable_0352fa7a(t_64);
r_79 = ((t_71) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_72 = __f0.clone();
t_73 = k_strata_kernel_query_plan_keyable_0352fa7a(t_64);
r_79 = ((t_73) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_74 = __f0.clone();
t_75 = k_strata_kernel_query_plan_keyable_0352fa7a(t_64);
r_79 = ((t_75) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_76 = __f0.clone();
t_77 = k_strata_kernel_query_plan_keyable_0352fa7a(t_64);
r_79 = ((t_77) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_78 = __f0.clone();
r_79 = 1u8;
}
_ => {
__nm_trap();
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
t_82 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
t_83 = t_82;
t_85 = 0u64;
t_86 = (x_62.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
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
__nm_Tstrata_types_Value::C1(__f0) => {
v_88 = __f0.clone();
r_94 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_89 = __f0.clone();
r_94 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_90 = __f0.clone();
r_94 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_91 = __f0.clone();
r_94 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_92 = __f0.clone();
r_94 = { let mut __t = t_83; let __v = t_84; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_93 = __f0.clone();
r_94 = t_83;
}
_ => {
__nm_trap();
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
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_106 = __f0;
{ let __nm_s = v_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_107 = __f0;
r_208 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k6b0857c9();
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_108 = __f0;
x_109 = v_108;
t_110 = 0u8;
t_112 = 0u64;
t_113 = (x_109.len() as u64);
'l_L_114: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_112) >= (t_113)) as u8)) != 0 {
break 'l_L_114;
} else {
}
t_111 = x_109[__nm_ix(t_112)].clone();
if (t_110) != 0 {
r_127 = 1u8;
} else {
{ let __nm_s = t_111.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_126 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_115 = __f0.clone();
t_116 = k_strata_kernel_query_plan_keyable_0352fa7a(t_111);
r_126 = ((t_116) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_query_plan_keyable_0352fa7a(t_111);
r_126 = ((t_118) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_119 = __f0.clone();
t_120 = k_strata_kernel_query_plan_keyable_0352fa7a(t_111);
r_126 = ((t_120) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_query_plan_keyable_0352fa7a(t_111);
r_126 = ((t_122) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_123 = __f0.clone();
t_124 = k_strata_kernel_query_plan_keyable_0352fa7a(t_111);
r_126 = ((t_124) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_125 = __f0.clone();
r_126 = 1u8;
}
_ => {
__nm_trap();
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
t_129 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
t_130 = t_129;
t_132 = 0u64;
t_133 = (x_109.len() as u64);
'l_L_134: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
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
__nm_Tstrata_types_Value::C1(__f0) => {
v_135 = __f0.clone();
r_141 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_136 = __f0.clone();
r_141 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_137 = __f0.clone();
r_141 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_138 = __f0.clone();
r_141 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_139 = __f0.clone();
r_141 = { let mut __t = t_130; let __v = t_131; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_140 = __f0.clone();
r_141 = t_130;
}
_ => {
__nm_trap();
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
t_148 = k_std_set_elements_3363022d(x_144);
t_149 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(v_57.f_0, t_148)) };
r_150 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_149)) };
}
r_151 = r_150;
}
r_208 = r_151;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_152 = __f0;
t_153 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_154 = k_std_map_get_ede6dc89_u(t_153, a2.clone(), v_152);
{ let __nm_s = t_154;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_163 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_155 = __f0;
{ let __nm_s = v_155;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_162 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_156 = __f0;
r_162 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_157 = __f0;
r_162 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_158 = __f0;
r_162 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_159 = __f0;
r_162 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_160 = __f0;
r_162 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_161 = __f0;
r_162 = v_161;
}
_ => {
__nm_trap();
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
if ((((t_167) >= (t_168)) as u8)) != 0 {
break 'l_L_169;
} else {
}
t_166 = x_164[__nm_ix(t_167)].clone();
if (t_165) != 0 {
r_182 = 1u8;
} else {
{ let __nm_s = t_166.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_181 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_170 = __f0.clone();
t_171 = k_strata_kernel_query_plan_keyable_0352fa7a(t_166);
r_181 = ((t_171) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_172 = __f0.clone();
t_173 = k_strata_kernel_query_plan_keyable_0352fa7a(t_166);
r_181 = ((t_173) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_174 = __f0.clone();
t_175 = k_strata_kernel_query_plan_keyable_0352fa7a(t_166);
r_181 = ((t_175) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_176 = __f0.clone();
t_177 = k_strata_kernel_query_plan_keyable_0352fa7a(t_166);
r_181 = ((t_177) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_178 = __f0.clone();
t_179 = k_strata_kernel_query_plan_keyable_0352fa7a(t_166);
r_181 = ((t_179) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_180 = __f0.clone();
r_181 = 1u8;
}
_ => {
__nm_trap();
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
t_184 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596();
t_185 = t_184;
t_187 = 0u64;
t_188 = (x_164.len() as u64);
'l_L_189: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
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
__nm_Tstrata_types_Value::C1(__f0) => {
v_190 = __f0.clone();
r_196 = { let mut __t = t_185; let __v = t_186; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_191 = __f0.clone();
r_196 = { let mut __t = t_185; let __v = t_186; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_192 = __f0.clone();
r_196 = { let mut __t = t_185; let __v = t_186; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_193 = __f0.clone();
r_196 = { let mut __t = t_185; let __v = t_186; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_194 = __f0.clone();
r_196 = { let mut __t = t_185; let __v = t_186; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_195 = __f0.clone();
r_196 = t_185;
}
_ => {
__nm_trap();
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
t_203 = k_std_set_elements_3363022d(x_199);
t_204 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(v_57.f_0, t_203)) };
r_205 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_204)) };
}
r_206 = r_205;
}
r_208 = r_206;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_207 = __f0;
r_208 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k6b0857c9();
}
_ => {
__nm_trap();
}
}
}
r_211 = r_208;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_209 = __f0;
v_210 = __f1;
r_211 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k6b0857c9();
}
_ => {
__nm_trap();
}
}
}
r_213 = r_211;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_212 = __f0;
r_213 = k_strata_kernel_query_plan_filter_access_441a7a56_u_k6b0857c9();
}
_ => {
__nm_trap();
}
}
}
r_215 = r_213;
}
__nm_Tstd_Option_6916384a::C1(__f0) => {
v_214 = __f0.clone();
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
r_217 = k_strata_kernel_query_plan_filter_access_441a7a56_u_kf23e7522();
}
__nm_Tstd_Option_6916384a::C1(__f0) => {
v_216 = __f0;
r_217 = v_216;
}
_ => {
__nm_trap();
}
}
}
r_218 = r_217;
}
_ => {
__nm_trap();
}
}
}
r_219 = r_218;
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

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __nm_konst(6788039913086796635u64, "k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66", k_strata_kernel_query_plan_filter_access_441a7a56_u_k15bc1f66__nm_init) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612__nm_init() -> Tstd_Option_6916384a {
let mut t_0: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
t_0 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C1) };
return Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612() -> Tstd_Option_6916384a { __nm_konst(16901437349305694577u64, "k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612", k_strata_kernel_query_plan_filter_access_441a7a56_u_k1dd12612__nm_init) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_k6b0857c9__nm_init() -> Tstd_Option_6916384a {
return Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_k6b0857c9() -> Tstd_Option_6916384a { __nm_konst(14043917035919739157u64, "k_strata_kernel_query_plan_filter_access_441a7a56_u_k6b0857c9", k_strata_kernel_query_plan_filter_access_441a7a56_u_k6b0857c9__nm_init) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596__nm_init() -> Arc<Vec<Tstrata_types_Value>> {
return Arc::new(Vec::<Tstrata_types_Value>::new());
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596() -> Arc<Vec<Tstrata_types_Value>> { __nm_konst(9914429232110792910u64, "k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596", k_strata_kernel_query_plan_filter_access_441a7a56_u_kd7040596__nm_init) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(17281920157843966116u64, "k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720", k_strata_kernel_query_plan_filter_access_441a7a56_u_kf1430720__nm_init) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kf23e7522__nm_init() -> Tstrata_kernel_query_plan_FilterAccess {
return Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kf23e7522() -> Tstrata_kernel_query_plan_FilterAccess { __nm_konst(5919033667756148243u64, "k_strata_kernel_query_plan_filter_access_441a7a56_u_kf23e7522", k_strata_kernel_query_plan_filter_access_441a7a56_u_kf23e7522__nm_init) }

fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86__nm_init() -> Tstd_Option_6916384a {
let mut t_0: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
t_0 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
return Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86() -> Tstd_Option_6916384a { __nm_konst(15401351100054617999u64, "k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86", k_strata_kernel_query_plan_filter_access_441a7a56_u_kfcf4ea86__nm_init) }

pub fn k_strata_kernel_query_plan_flip_d1a56db3(mut a0: Tstrata_types_CmpOp) -> Tstrata_types_CmpOp {
let mut r_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k591223e5();
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb();
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80();
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031();
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k2313232f();
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6() -> Tstrata_types_CmpOp { __nm_konst(16238081715967533975u64, "k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6", k_strata_kernel_query_plan_flip_d1a56db3_k01b2a0d6__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80() -> Tstrata_types_CmpOp { __nm_konst(846196335947520687u64, "k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80", k_strata_kernel_query_plan_flip_d1a56db3_k0a505c80__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_k2313232f__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k2313232f() -> Tstrata_types_CmpOp { __nm_konst(2271931879586503204u64, "k_strata_kernel_query_plan_flip_d1a56db3_k2313232f", k_strata_kernel_query_plan_flip_d1a56db3_k2313232f__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb() -> Tstrata_types_CmpOp { __nm_konst(9583229560068677081u64, "k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb", k_strata_kernel_query_plan_flip_d1a56db3_k548f47bb__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_k591223e5__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_k591223e5() -> Tstrata_types_CmpOp { __nm_konst(3854954840696544809u64, "k_strata_kernel_query_plan_flip_d1a56db3_k591223e5", k_strata_kernel_query_plan_flip_d1a56db3_k591223e5__nm_init) }

fn k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031__nm_init() -> Tstrata_types_CmpOp {
return Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031() -> Tstrata_types_CmpOp { __nm_konst(17477019532274550650u64, "k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031", k_strata_kernel_query_plan_flip_d1a56db3_kfd80d031__nm_init) }

pub fn k_strata_kernel_query_plan_indexable_e8945287_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<String>) -> Tstrata_types_Result_567d44e7 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: u32 = 0u32;
let mut t_11: u8 = 0u8;
let mut t_19: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut x_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_25: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_32: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_33: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_35: u64 = 0u64;
let mut v_36: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_37: u8 = 0u8;
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut r_41: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut r_46: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut r_49: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut r_50: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
t_0 = k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c();
x_1 = k_std_str_starts_with_27c40306_u(a1.clone(), t_0);
if (x_1) != 0 {
t_2 = k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232();
t_3 = __nm_cat(a1, &*{t_2});
r_50 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_3)) };
} else {
x_4 = k_std_str_char_len_96e96389(a1.clone());
t_5 = Big::S(1i64);
t_6 = __nm_blt(x_4.clone(), t_5);
if (t_6) != 0 {
r_22 = 0u8;
} else {
t_7 = Big::S(64i64);
t_8 = __nm_blt(t_7, x_4);
if (t_8) != 0 {
r_21 = 0u8;
} else {
t_9 = Big::S(0i64);
t_10 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_9);
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(t_10);
if (t_11) != 0 {
t_19 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_query_plan_indexable_e8945287_u_l_12(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_20 = k_std_str_all_chars_2cab6ee1_u(a1.clone(), t_19);
} else {
r_20 = 0u8;
}
r_21 = r_20;
}
r_22 = r_21;
}
if (r_22) != 0 {
x_23 = Tstrata_types_FieldId { f_0: a1.clone() };
t_24 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_25 = k_std_map_get_57f6cd71_u(t_24, a0.f_2, x_23.clone());
{ let __nm_s = x_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_26 = k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b();
t_27 = a0.f_0.f_0;
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(a1, &*{t_28});
r_46 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_29)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_30 = __f0;
{ let __nm_s = v_30.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
{ let __nm_s = v_30.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_33 = __f0.clone();
r_37 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_37 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_37 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_37) != 0 {
t_38 = k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b();
t_39 = __nm_cat(a1, &*{t_38});
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_39)) };
} else {
t_40 = Tstd_Tuple2_0a298ea2 { f_0: x_23, f_1: v_30 };
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C0(t_40)) };
}
r_45 = r_41;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_42 = __f0.clone();
t_43 = k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac();
t_44 = __nm_cat(a1, &*{t_43});
r_45 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_44)) };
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
r_49 = r_46;
} else {
t_47 = k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e();
t_48 = __nm_cat(a1, &*{t_47});
r_49 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_48)) };
}
r_50 = r_49;
}
return r_50;
}

fn k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a system attribute, which the record index does not hold"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232() -> Arc<String> { __nm_konst(9744226568420169767u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232", k_strata_kernel_query_plan_indexable_e8945287_u_kaae55232__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field name"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e() -> Arc<String> { __nm_konst(10417970725217929484u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e", k_strata_kernel_query_plan_indexable_e8945287_u_kae9cf56e__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a list field, whose index holds its items, not its value"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b() -> Arc<String> { __nm_konst(10242394447632496611u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b", k_strata_kernel_query_plan_indexable_e8945287_u_kb9d7990b__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field of "));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b() -> Arc<String> { __nm_konst(6463271324134655559u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b", k_strata_kernel_query_plan_indexable_e8945287_u_kc0b2321b__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a read condition, and candidates taken from its index would show through the order and the page boundaries what a reader may not read"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac() -> Arc<String> { __nm_konst(6828058986765254199u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac", k_strata_kernel_query_plan_indexable_e8945287_u_kd59b67ac__nm_init) }

fn k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c() -> Arc<String> { __nm_konst(14472249362615456705u64, "k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c", k_strata_kernel_query_plan_indexable_e8945287_u_kdb0a810c__nm_init) }

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_l_12(mut a0: u32) -> u8 {
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
t_13 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_13) != 0 {
r_18 = 1u8;
} else {
t_14 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_14) != 0 {
r_17 = 1u8;
} else {
t_15 = k_std_char_code_b1b749bb(a0);
t_16 = Big::S(95i64);
r_17 = __nm_beq(t_15, t_16);
}
r_18 = r_17;
}
return r_18;
}

pub fn k_strata_kernel_query_plan_keyable_0352fa7a(mut a0: Tstrata_types_Value) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = k_strata_kernel_limits_encoded_len_e589fe17(a0);
t_1 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
return __nm_ble(t_0, t_1);
}

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_QueryDef) -> Tstd_Option_e957be88 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_3: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_13: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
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
let mut r_50: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_query_plan_scalar_669f4979(v_0.clone());
if (t_1) != 0 {
t_2 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(v_0)) };
r_3 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_2)) };
} else {
r_3 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
r_50 = r_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0;
v_5 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_d3ea80de_u(t_10, a1.f_3, v_9.clone());
if (t_11) != 0 {
t_12 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C1(v_9)) };
r_13 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_12)) };
} else {
r_13 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
r_50 = r_13;
}
__nm_Tstrata_types_Expr::C4 => {
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C5 => {
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_14 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_15 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_16 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_17 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_18 = __f0;
v_19 = __f1;
v_20 = __f2;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_23 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_24 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_25 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_26 = __f0;
v_27 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_28 = __f0;
v_29 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_30 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_31 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_32 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
v_36 = __f3;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_40 = __f0;
v_41 = __f1;
v_42 = __f2;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_45 = __f0;
v_46 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_47 = __f0;
v_48 = __f1;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_49 = __f0;
r_50 = k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e();
}
_ => {
__nm_trap();
}
}
}
return r_50;
}

fn k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e__nm_init() -> Tstd_Option_e957be88 {
return Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e() -> Tstd_Option_e957be88 { __nm_konst(17282760488732169454u64, "k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e", k_strata_kernel_query_plan_operand_of_00ddc466_u_k5150c02e__nm_init) }

fn k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d__nm_init() -> Tstd_Option_e957be88 {
let mut t_0: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
t_0 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C2) };
return Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d() -> Tstd_Option_e957be88 { __nm_konst(1638002156136690206u64, "k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d", k_strata_kernel_query_plan_operand_of_00ddc466_u_kac4a655d__nm_init) }

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u(mut a0: Tstrata_kernel_query_plan_Operand, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstd_Option_c822ccc5 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_9: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_10: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_11: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_0 = __f0;
r_11 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_0)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_ede6dc89_u(t_2, a1, v_1);
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_5 = k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea();
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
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
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_661ee55f::C0 => {
r_10 = k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d();
}
__nm_Tstd_Option_661ee55f::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_9 = k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3();
}
__nm_Tstrata_types_Principal::C1 => {
r_9 = k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_7 = __f0;
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_7.f_0)) };
r_9 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_8)) };
}
_ => {
__nm_trap();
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

fn k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d__nm_init() -> Tstd_Option_c822ccc5 {
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d() -> Tstd_Option_c822ccc5 { __nm_konst(402512253906947021u64, "k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d", k_strata_kernel_query_plan_operand_value_8b39809b_u_k52c54a0d__nm_init) }

fn k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea() -> Tstrata_types_Value { __nm_konst(11393827284432605073u64, "k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea", k_strata_kernel_query_plan_operand_value_8b39809b_u_kb0b7d8ea__nm_init) }

fn k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3__nm_init() -> Tstd_Option_c822ccc5 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
return Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_0)) };
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3() -> Tstd_Option_c822ccc5 { __nm_konst(11182264082580280207u64, "k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3", k_strata_kernel_query_plan_operand_value_8b39809b_u_ke13d58e3__nm_init) }

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_10: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_11: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Big = Big::default();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_21: Arc<String> = Arc::new(String::new());
let mut r_22: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_23: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_24: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384();
t_1 = __nm_seq(&*{a1.clone()}, &*{t_0});
t_2 = k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208();
t_3 = __nm_seq(&*{a1.clone()}, &*{t_2});
t_4 = ((t_1) | (t_3));
if (t_4) != 0 {
r_24 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
t_5 = k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609();
t_6 = k_std_str_starts_with_27c40306_u(a1.clone(), t_5);
if (t_6) != 0 {
t_7 = k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281();
t_8 = __nm_cat(a1, &*{t_7});
r_23 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_8)) };
} else {
t_9 = k_strata_kernel_query_plan_indexable_e8945287_u(a0, a1.clone());
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_10 = __f0;
t_11 = v_10.f_1.f_2;
t_12 = k_strata_kernel_query_plan_rangeable_fa804c60(t_11);
if (t_12) != 0 {
r_20 = k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2();
} else {
t_13 = k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9();
t_14 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_15 = __nm_bdec(t_14);
t_16 = k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = __nm_cat(t_13, &*{t_17});
t_19 = __nm_cat(a1, &*{t_18});
r_20 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_19)) };
}
r_22 = r_20;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_21 = __f0;
r_22 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_21)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
r_24 = r_23;
}
return r_24;
}

fn k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609() -> Arc<String> { __nm_konst(13330169132831165142u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609", k_strata_kernel_query_plan_orderable_1ea09936_u_k201ad609__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2() -> Tstrata_types_Result_6525f067 { __nm_konst(11682952465761816954u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2", k_strata_kernel_query_plan_orderable_1ea09936_u_k791f50c2__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208__nm_init() -> Arc<String> {
return Arc::new(String::from("$updated_at"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208() -> Arc<String> { __nm_konst(5269006204943104847u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208", k_strata_kernel_query_plan_orderable_1ea09936_u_kca906208__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an integer or time field, and the pair index orders only integers and times (text longer than "));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9() -> Arc<String> { __nm_konst(6512935013681597166u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9", k_strata_kernel_query_plan_orderable_1ea09936_u_kd65465b9__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_at"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384() -> Arc<String> { __nm_konst(16124999064113411445u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384", k_strata_kernel_query_plan_orderable_1ea09936_u_kdcc18384__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a system attribute the pair index does not order by (it orders by $created_at, $updated_at and integer and time fields)"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281() -> Arc<String> { __nm_konst(17114519283773059598u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281", k_strata_kernel_query_plan_orderable_1ea09936_u_ke6f8f281__nm_init) }

fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes has no key, and references and truth values have no order)"));
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b() -> Arc<String> { __nm_konst(13111756689632882118u64, "k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b", k_strata_kernel_query_plan_orderable_1ea09936_u_ke7d1d46b__nm_init) }

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut a2: Tstrata_types_OrderKey) -> Tstrata_types_Result_e4ffcd7d {
let mut t_0: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_3: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_4: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_10: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_11: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_12: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_13: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_14: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_15: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut v_26: Arc<String> = Arc::new(String::new());
let mut r_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_28: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_29: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_30: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_31: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_32: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut r_33: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_34: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_35: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut x_36: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_37: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_38: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: u8 = 0u8;
let mut v_43: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_44: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_45: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_46: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_47: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_48: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_49: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut v_50: Arc<String> = Arc::new(String::new());
let mut t_51: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut v_60: Arc<String> = Arc::new(String::new());
let mut r_61: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_62: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_63: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_64: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_65: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut r_66: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_67: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_68: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut x_69: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut v_73: Arc<String> = Arc::new(String::new());
let mut r_74: Arc<String> = Arc::new(String::new());
let mut v_75: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_76: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut r_83: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
t_0 = k_strata_kernel_query_plan_orderable_1ea09936_u(a0.clone(), a2.f_0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc();
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_8 = __nm_seq(&*{t_4.f_0.clone()}, &*{a2.f_0.clone()});
if (t_8) != 0 {
r_33 = t_3;
} else {
{ let __nm_s = t_4.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_9 = __f0;
t_10 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_4.f_0.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_11 = __f0;
t_12 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_9)) };
t_13 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_14 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_11.f_0, f_1: t_12, f_2: t_13 };
t_15 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_14)) };
r_28 = Tstd_Tuple2_e4792496 { f_0: t_15, f_1: t_3.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72();
{ let __nm_s = t_3.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_18 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf();
t_19 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a();
t_20 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432();
t_21 = __nm_cat(t_20, &*{v_16});
t_22 = __nm_cat(a2.f_0.clone(), &*{t_21});
t_23 = __nm_cat(t_19, &*{t_22});
t_24 = __nm_cat(t_4.f_0, &*{t_23});
t_25 = __nm_cat(t_18, &*{t_24});
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_25)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_26 = __f0.clone();
r_27 = t_3.f_1;
}
_ => {
__nm_trap();
}
}
}
r_28 = Tstd_Tuple2_e4792496 { f_0: t_17, f_1: r_27 };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_28;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_29 = __f0;
r_32 = t_3;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_30 = __f0;
v_31 = __f1;
r_32 = t_3;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
r_35 = r_33;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_34 = __f0.clone();
r_35 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_35;
t_5 = (t_5).wrapping_add(1u64);
}
x_36 = t_3;
t_37 = x_36;
t_39 = 0u64;
t_40 = (a1.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = a1[__nm_ix(t_39)].clone();
{ let __nm_s = t_37.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_42 = __nm_seq(&*{t_38.f_0.clone()}, &*{a2.f_0.clone()});
if (t_42) != 0 {
r_66 = t_37;
} else {
{ let __nm_s = t_38.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_43 = __f0;
r_65 = t_37;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_44 = __f0;
t_45 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_38.f_0.clone());
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_46 = __f0;
t_47 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(a2.f_0.clone(), a2.f_1.clone())) };
t_48 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_46.f_0, f_1: v_44, f_2: t_47 };
t_49 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_48)) };
r_62 = Tstd_Tuple2_e4792496 { f_0: t_49, f_1: t_37.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_50 = __f0;
t_51 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72();
{ let __nm_s = t_37.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_52 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf();
t_53 = k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a();
t_54 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432();
t_55 = __nm_cat(t_54, &*{v_50});
t_56 = __nm_cat(a2.f_0.clone(), &*{t_55});
t_57 = __nm_cat(t_53, &*{t_56});
t_58 = __nm_cat(t_38.f_0, &*{t_57});
t_59 = __nm_cat(t_52, &*{t_58});
r_61 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_59)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_60 = __f0.clone();
r_61 = t_37.f_1;
}
_ => {
__nm_trap();
}
}
}
r_62 = Tstd_Tuple2_e4792496 { f_0: t_51, f_1: r_61 };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_62;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_63 = __f0;
v_64 = __f1;
r_65 = t_37;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
r_68 = r_66;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_67 = __f0.clone();
r_68 = t_37;
}
_ => {
__nm_trap();
}
}
}
t_37 = r_68;
t_39 = (t_39).wrapping_add(1u64);
}
x_69 = t_37;
{ let __nm_s = x_69.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd91190e::C0 => {
{ let __nm_s = x_69.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_70 = k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b();
t_71 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66();
t_72 = __nm_cat(a2.f_0, &*{t_71});
r_74 = __nm_cat(t_70, &*{t_72});
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_73 = __f0;
r_74 = v_73;
}
_ => {
__nm_trap();
}
}
}
r_76 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(r_74)) };
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_75 = __f0;
r_76 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_76;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f();
t_79 = k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df();
t_80 = __nm_cat(t_79, &*{v_77});
t_81 = __nm_cat(a2.f_0, &*{t_80});
t_82 = __nm_cat(t_78, &*{t_81});
r_83 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
return r_83;
}

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432__nm_init() -> Arc<String> {
return Arc::new(String::from(") cannot serve it: "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432() -> Arc<String> { __nm_konst(614045462467347031u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432", k_strata_kernel_query_plan_pair_plan_12e77709_u_k0224e432__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df__nm_init() -> Arc<String> {
return Arc::new(String::from(") serves it: "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df() -> Arc<String> { __nm_konst(15705547375681431469u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df", k_strata_kernel_query_plan_pair_plan_12e77709_u_k14f123df__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf__nm_init() -> Arc<String> {
return Arc::new(String::from("the pair index ("));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf() -> Arc<String> { __nm_konst(12013228901547984445u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf", k_strata_kernel_query_plan_pair_plan_12e77709_u_k4c9b1bcf__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66__nm_init() -> Arc<String> {
return Arc::new(String::from(") would serve."));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66() -> Arc<String> { __nm_konst(5048945102207607373u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66", k_strata_kernel_query_plan_pair_plan_12e77709_u_k67a3db66__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc__nm_init() -> Tstd_Tuple2_e4792496 {
let mut t_0: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstd_Tuple2_e4792496 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc() -> Tstd_Tuple2_e4792496 { __nm_konst(2466518182153952013u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc", k_strata_kernel_query_plan_pair_plan_12e77709_u_ka9689fbc__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72__nm_init() -> Tstd_Option_cd91190e {
return Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72() -> Tstd_Option_cd91190e { __nm_konst(13768645303640399882u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72", k_strata_kernel_query_plan_pair_plan_12e77709_u_kcda9bd72__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a() -> Arc<String> { __nm_konst(8131159403459657083u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a", k_strata_kernel_query_plan_pair_plan_12e77709_u_kd995e55a__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f__nm_init() -> Arc<String> {
return Arc::new(String::from("no pair index (field, "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f() -> Arc<String> { __nm_konst(7844887180710020714u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f", k_strata_kernel_query_plan_pair_plan_12e77709_u_ke0e13c1f__nm_init) }

fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b__nm_init() -> Arc<String> {
return Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level on another field, which a pair index (field, "));
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b() -> Arc<String> { __nm_konst(4627098884771045050u64, "k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b", k_strata_kernel_query_plan_pair_plan_12e77709_u_ke971b96b__nm_init) }

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Arc<String> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_10: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut v_14: Arc<String> = Arc::new(String::new());
let mut r_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_29: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut x_35: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_40: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_41: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut v_43: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut v_45: Arc<String> = Arc::new(String::new());
let mut r_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut r_52: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_61: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_62: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_63: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_64: Arc<String> = Arc::new(String::new());
let mut v_65: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_66: Arc<String> = Arc::new(String::new());
let mut v_67: Arc<String> = Arc::new(String::new());
let mut r_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut r_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut r_81: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_82: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_83: Arc<String> = Arc::new(String::new());
let mut r_84: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_85: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut v_89: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_90: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_91: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_93: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_94: u64 = 0u64;
let mut t_95: u64 = 0u64;
let mut t_97: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_99: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_100: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_101: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_102: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_103: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_104: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_105: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_106: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_107: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_108: Arc<String> = Arc::new(String::new());
let mut v_109: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_110: Arc<String> = Arc::new(String::new());
let mut v_111: Arc<String> = Arc::new(String::new());
let mut r_112: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_113: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut r_123: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_124: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_125: Arc<String> = Arc::new(String::new());
let mut r_126: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_127: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_130: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_131: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_134: u64 = 0u64;
let mut t_135: u64 = 0u64;
let mut t_137: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_138: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_139: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_140: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_141: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_142: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_143: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_144: u64 = 0u64;
let mut t_145: u64 = 0u64;
let mut v_147: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_148: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_149: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_150: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_151: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_152: Arc<String> = Arc::new(String::new());
let mut r_153: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_154: Arc<String> = Arc::new(String::new());
let mut t_155: Big = Big::default();
let mut t_156: Big = Big::default();
let mut t_157: u8 = 0u8;
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_161: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_162: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Big = Big::default();
let mut t_169: Big = Big::default();
let mut t_170: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_171: Arc<String> = Arc::new(String::new());
let mut t_172: Arc<String> = Arc::new(String::new());
let mut t_173: Arc<String> = Arc::new(String::new());
let mut r_174: Arc<String> = Arc::new(String::new());
let mut r_175: Arc<String> = Arc::new(String::new());
let mut r_176: Arc<String> = Arc::new(String::new());
let mut v_177: Arc<String> = Arc::new(String::new());
let mut r_178: Arc<String> = Arc::new(String::new());
let mut r_179: Arc<String> = Arc::new(String::new());
let mut v_180: Arc<String> = Arc::new(String::new());
let mut r_181: Arc<String> = Arc::new(String::new());
let mut v_182: Arc<String> = Arc::new(String::new());
let mut r_183: Arc<String> = Arc::new(String::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a1.f_1.clone());
t_2 = Big::S(1i64);
t_3 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
t_5 = Big::S(0i64);
t_6 = Big::S(1i64);
t_7 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_7.clone(), t_5.clone()), t_6.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_8 = __nm_arr_slice("strata.kernel.query_plan.plan_hint", a1.f_4.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(t_6)) as u64));
t_9 = Tstrata_types_QueryDef { f_0: a1.f_0.clone(), f_1: a1.f_1.clone(), f_2: a1.f_2.clone(), f_3: a1.f_3.clone(), f_4: t_8, f_5: a1.f_5.clone(), f_6: a1.f_6.clone(), f_7: a1.f_7.clone(), f_8: a1.f_8.clone() };
x_10 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_9);
{ let __nm_s = x_10.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
t_11 = k_strata_kernel_query_plan_describe_e06a09b4(x_10);
r_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_kernel_query_plan_describe_e06a09b4(x_10);
r_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_13)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_14 = __f0.clone();
r_15 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_27 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad();
t_18 = Big::S(0i64);
t_19 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_18.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_20 = a1.f_4[__nm_ix(((__nm_btos(t_18)) as u64))].clone();
t_21 = __nm_cat(t_17, &*{t_20.f_0});
t_22 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = __nm_cat(t_23, &*{v_16});
t_25 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71();
t_26 = __nm_cat(t_24, &*{t_25});
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_26)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
} else {
r_28 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
x_29 = r_28;
{ let __nm_s = x_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_30 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_31 = Big::S(1i64);
t_32 = __nm_beq(t_30, t_31);
if (t_32) != 0 {
t_33 = Big::S(0i64);
t_34 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_33.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_35 = a1.f_4[__nm_ix(((__nm_btos(t_33)) as u64))].clone();
t_36 = k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e();
t_37 = __nm_seq(&*{x_35.f_0.clone()}, &*{t_36});
t_38 = ((t_37) & (x_35.f_1.clone()));
if (t_38) != 0 {
t_39 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5();
t_40 = Tstrata_types_QueryDef { f_0: a1.f_0.clone(), f_1: a1.f_1.clone(), f_2: a1.f_2.clone(), f_3: a1.f_3.clone(), f_4: t_39, f_5: a1.f_5.clone(), f_6: a1.f_6.clone(), f_7: a1.f_7.clone(), f_8: a1.f_8.clone() };
x_41 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_40);
{ let __nm_s = x_41.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
t_42 = k_strata_kernel_query_plan_describe_e06a09b4(x_41);
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_42)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_query_plan_describe_e06a09b4(x_41);
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_44)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_45 = __f0.clone();
r_46 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_52 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_47 = __f0;
t_48 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f();
t_49 = __nm_cat(t_48, &*{v_47});
t_50 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71();
t_51 = __nm_cat(t_49, &*{t_50});
r_52 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
} else {
r_53 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
x_54 = r_53;
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_55 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f();
t_56 = __nm_seq(&*{x_35.f_0.clone()}, &*{t_55});
t_57 = ((t_56) ^ (1u8));
if (t_57) != 0 {
t_58 = k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b();
t_59 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f();
t_60 = Tstrata_types_OrderKey { f_0: t_59, f_1: x_35.f_1.clone() };
t_61 = { let mut __t = t_58; let __v = t_60; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
t_62 = Tstrata_types_QueryDef { f_0: a1.f_0.clone(), f_1: a1.f_1.clone(), f_2: a1.f_2.clone(), f_3: a1.f_3.clone(), f_4: t_61, f_5: a1.f_5.clone(), f_6: a1.f_6.clone(), f_7: a1.f_7.clone(), f_8: a1.f_8.clone() };
x_63 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_62);
{ let __nm_s = x_63.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
t_64 = k_strata_kernel_query_plan_describe_e06a09b4(x_63);
r_68 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_64)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_65 = __f0.clone();
t_66 = k_strata_kernel_query_plan_describe_e06a09b4(x_63);
r_68 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_66)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_67 = __f0.clone();
r_68 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_81 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_69 = __f0;
t_70 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0();
if (x_35.f_1) != 0 {
r_71 = k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f();
} else {
r_71 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9();
}
t_72 = __nm_cat(t_70, &*{r_71});
t_73 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = __nm_cat(t_74, &*{x_35.f_0});
t_76 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801();
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = __nm_cat(t_77, &*{v_69});
t_79 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71();
t_80 = __nm_cat(t_78, &*{t_79});
r_81 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_80)) };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
} else {
r_82 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
r_84 = r_82;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_83 = __f0;
r_84 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_83)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
} else {
r_85 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
x_86 = r_85;
{ let __nm_s = x_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_87 = a1.f_1.f_0;
t_88 = k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc();
r_179 = __nm_cat(t_87, &*{t_88});
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_89 = __f0;
t_90 = k_std_map_entries_c5154c12(v_89.f_2.clone());
t_91 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
t_92 = t_91;
t_94 = 0u64;
t_95 = (t_90.len() as u64);
'l_L_96: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
if ((((t_94) >= (t_95)) as u8)) != 0 {
break 'l_L_96;
} else {
}
t_93 = t_90[__nm_ix(t_94)].clone();
{ let __nm_s = t_92.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_97 = t_93.f_1.f_6.clone();
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_124 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_98 = __f0;
t_99 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_100 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_101 = k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356();
t_102 = Tstrata_types_FieldDef { f_6: t_101, ..t_93.f_1 };
t_103 = k_std_map_insert_26864234_u(t_100, v_89.f_2.clone(), t_93.f_0.clone(), t_102);
t_104 = Tstrata_types_ObjectTypeDef { f_0: v_89.f_0.clone(), f_1: v_89.f_1.clone(), f_2: t_103, f_3: v_89.f_3.clone(), f_4: v_89.f_4.clone(), f_5: v_89.f_5.clone(), f_6: v_89.f_6.clone(), f_7: v_89.f_7.clone(), f_8: v_89.f_8.clone(), f_9: v_89.f_9.clone(), f_10: v_89.f_10.clone() };
t_105 = k_std_map_insert_45005843_u(t_99, a0.f_1.clone(), a1.f_1.clone(), t_104);
x_106 = Tstrata_types_TenantSchema { f_0: a0.f_0.clone(), f_1: t_105, f_2: a0.f_2.clone(), f_3: a0.f_3.clone(), f_4: a0.f_4.clone(), f_5: a0.f_5.clone(), f_6: a0.f_6.clone(), f_7: a0.f_7.clone(), f_8: a0.f_8.clone(), f_9: a0.f_9.clone(), f_10: a0.f_10.clone(), f_11: a0.f_11.clone(), f_12: a0.f_12.clone(), f_13: a0.f_13.clone(), f_14: a0.f_14.clone(), f_15: a0.f_15.clone(), f_16: a0.f_16.clone(), f_17: a0.f_17.clone(), f_18: a0.f_18.clone(), f_19: a0.f_19.clone(), f_20: a0.f_20.clone(), f_21: a0.f_21.clone(), f_22: a0.f_22.clone(), f_23: a0.f_23.clone(), f_24: a0.f_24.clone() };
x_107 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_106, a1.clone());
{ let __nm_s = x_107.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
t_108 = k_strata_kernel_query_plan_describe_e06a09b4(x_107);
r_112 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_108)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_query_plan_describe_e06a09b4(x_107);
r_112 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_110)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_111 = __f0.clone();
r_112 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
{ let __nm_s = x_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_123 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_114 = __f0;
t_115 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868();
t_116 = t_93.f_0.f_0;
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = __nm_cat(t_119, &*{v_114});
t_121 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb();
t_122 = __nm_cat(t_120, &*{t_121});
r_123 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_122)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_126 = r_124;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_125 = __f0.clone();
r_126 = t_92;
}
_ => {
__nm_trap();
}
}
}
t_92 = r_126;
t_94 = (t_94).wrapping_add(1u64);
}
x_127 = t_92;
{ let __nm_s = x_127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_130 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_128 = __f0.clone();
t_129 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0();
r_130 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_128, t_129);
}
_ => {
__nm_trap();
}
}
}
t_131 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762();
t_132 = t_131;
t_134 = 0u64;
t_135 = (r_130.len() as u64);
'l_L_136: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
if ((((t_134) >= (t_135)) as u8)) != 0 {
break 'l_L_136;
} else {
}
t_133 = r_130[__nm_ix(t_134)].clone();
t_137 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_133, a1.clone());
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_139 = t_132;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
v_138 = __f0;
r_139 = { let mut __t = t_132; let __v = v_138; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_132 = r_139;
t_134 = (t_134).wrapping_add(1u64);
}
x_140 = t_132;
t_141 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
t_142 = t_141;
t_144 = 0u64;
t_145 = (x_140.len() as u64);
'l_L_146: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = x_140[__nm_ix(t_144)].clone();
{ let __nm_s = t_142.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_143.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_147 = __f0;
r_151 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_143.f_0)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_148 = __f0;
r_151 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_143.f_0)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_149 = __f0;
v_150 = __f1;
r_151 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35();
}
_ => {
__nm_trap();
}
}
}
r_153 = r_151;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_152 = __f0.clone();
r_153 = t_142;
}
_ => {
__nm_trap();
}
}
}
t_142 = r_153;
t_144 = (t_144).wrapping_add(1u64);
}
{ let __nm_s = t_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_176 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_154 = __f0;
t_155 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_156 = Big::S(1i64);
t_157 = __nm_beq(t_155, t_156);
if (t_157) != 0 {
t_158 = Big::S(0i64);
t_159 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_158.clone(), Big::S(0i64))) | (__nm_ble(t_159, t_158.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_160 = a1.f_4[__nm_ix(((__nm_btos(t_158)) as u64))].clone();
t_161 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_89, x_140, t_160);
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
v_162 = __f0;
r_174 = k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3();
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
v_163 = __f0;
t_164 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7();
t_165 = __nm_cat(t_164, &*{v_154});
t_166 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb();
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = Big::S(0i64);
t_169 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_168.clone(), Big::S(0i64))) | (__nm_ble(t_169, t_168.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_170 = {a1.f_4}[__nm_ix(((__nm_btos(t_168)) as u64))].clone();
t_171 = __nm_cat(t_167, &*{t_170.f_0});
t_172 = k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046();
t_173 = __nm_cat(t_171, &*{t_172});
r_174 = __nm_cat(t_173, &*{v_163});
}
_ => {
__nm_trap();
}
}
}
r_175 = r_174;
} else {
r_175 = k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423();
}
r_176 = r_175;
}
_ => {
__nm_trap();
}
}
}
r_178 = r_176;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_177 = __f0;
r_178 = v_177;
}
_ => {
__nm_trap();
}
}
}
r_179 = r_178;
}
_ => {
__nm_trap();
}
}
}
r_181 = r_179;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_180 = __f0;
r_181 = v_180;
}
_ => {
__nm_trap();
}
}
}
r_183 = r_181;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_182 = __f0;
r_183 = v_182;
}
_ => {
__nm_trap();
}
}
}
return r_183;
}

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991__nm_init() -> Arc<String> {
return Arc::new(String::from(" instead of "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991() -> Arc<String> { __nm_konst(8243589717577259214u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991", k_strata_kernel_query_plan_plan_hint_8300d443_u_k0414b991__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f__nm_init() -> Arc<String> {
return Arc::new(String::from("ordering by the record id ascending would let "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f() -> Arc<String> { __nm_konst(6021916688275194120u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f", k_strata_kernel_query_plan_plan_hint_8300d443_u_k1899d98f__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb() -> Arc<String> { __nm_konst(743183979473765332u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb", k_strata_kernel_query_plan_plan_hint_8300d443_u_k4ea012fb__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71__nm_init() -> Arc<String> {
return Arc::new(String::from(" serve it"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71() -> Arc<String> { __nm_konst(3335391725373704847u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71", k_strata_kernel_query_plan_plan_hint_8300d443_u_k4f1a2d71__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_1 = Tstrata_types_OrderKey { f_0: Arc::new(String::from("$id")), f_1: 0u8 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(2627584853707063036u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5", k_strata_kernel_query_plan_plan_hint_8300d443_u_k52904ba5__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762__nm_init() -> Arc<Vec<Tstd_Tuple2_059acdc9>> {
return Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __nm_konst(7457353035479484686u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762", k_strata_kernel_query_plan_plan_hint_8300d443_u_k53aaa762__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7__nm_init() -> Arc<String> {
return Arc::new(String::from("no single change was found; the pair index ("));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7() -> Arc<String> { __nm_konst(1099844019324604046u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7", k_strata_kernel_query_plan_plan_hint_8300d443_u_k5468a1f7__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423__nm_init() -> Arc<String> {
return Arc::new(String::from("no single change was found; an index serves a top-level condition `field == value` or `field in list` on a field without a read condition, ordered by nothing, by the record id, by that field, or by an integer or time field, $created_at or $updated_at"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423() -> Arc<String> { __nm_konst(1011904628139475927u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423", k_strata_kernel_query_plan_plan_hint_8300d443_u_k6ca04423__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801__nm_init() -> Arc<String> {
return Arc::new(String::from(" would let "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801() -> Arc<String> { __nm_konst(16487960374697862100u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801", k_strata_kernel_query_plan_plan_hint_8300d443_u_k9a43f801__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(14435533399232488543u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0", k_strata_kernel_query_plan_plan_hint_8300d443_u_k9e1f6bf0__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an object type"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc() -> Arc<String> { __nm_konst(7810348485018129779u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc", k_strata_kernel_query_plan_plan_hint_8300d443_u_ka08529dc__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b__nm_init() -> Arc<Vec<Tstrata_types_OrderKey>> {
return Arc::new(Vec::<Tstrata_types_OrderKey>::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b() -> Arc<Vec<Tstrata_types_OrderKey>> { __nm_konst(11081033226097481670u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b", k_strata_kernel_query_plan_plan_hint_8300d443_u_ka5c4421b__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3__nm_init() -> Arc<String> {
return Arc::new(String::from("no single change was found"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3() -> Arc<String> { __nm_konst(208716431632335901u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3", k_strata_kernel_query_plan_plan_hint_8300d443_u_kb1c014f3__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad__nm_init() -> Arc<String> {
return Arc::new(String::from("ordering by "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad() -> Arc<String> { __nm_konst(10369502947116449435u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad", k_strata_kernel_query_plan_plan_hint_8300d443_u_kb961fcad__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868__nm_init() -> Arc<String> {
return Arc::new(String::from("removing the read condition of "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868() -> Arc<String> { __nm_konst(15758481770204277734u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868", k_strata_kernel_query_plan_plan_hint_8300d443_u_kbfc35868__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb__nm_init() -> Arc<String> {
return Arc::new(String::from(" serve it (a field with a read condition is never indexed, so that neither the order nor the page boundaries show it)"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb() -> Arc<String> { __nm_konst(11818805038737229296u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb", k_strata_kernel_query_plan_plan_hint_8300d443_u_kc2068adb__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f__nm_init() -> Arc<String> {
return Arc::new(String::from("$created_at"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f() -> Arc<String> { __nm_konst(14610385115569708015u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f", k_strata_kernel_query_plan_plan_hint_8300d443_u_kd8db278f__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35() -> Tstd_Option_ac72a09a { __nm_konst(15394763953244099067u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35", k_strata_kernel_query_plan_plan_hint_8300d443_u_kd97f9e35__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9() -> Arc<String> { __nm_konst(13905129218876017840u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9", k_strata_kernel_query_plan_plan_hint_8300d443_u_kdaffeae9__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356__nm_init() -> Tstd_Option_28e54c83 {
return Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356() -> Tstd_Option_28e54c83 { __nm_konst(12624741318348381524u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356", k_strata_kernel_query_plan_plan_hint_8300d443_u_ke0a00356__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e__nm_init() -> Arc<String> {
return Arc::new(String::from("$id"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e() -> Arc<String> { __nm_konst(3773408654551590055u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e", k_strata_kernel_query_plan_plan_hint_8300d443_u_ke436f63e__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f__nm_init() -> Arc<String> {
return Arc::new(String::from(" descending"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f() -> Arc<String> { __nm_konst(2213478950729756317u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f", k_strata_kernel_query_plan_plan_hint_8300d443_u_keafc6b9f__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046__nm_init() -> Arc<String> {
return Arc::new(String::from(") is the one its filter and order point at, and "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046() -> Arc<String> { __nm_konst(17027779476490108993u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046", k_strata_kernel_query_plan_plan_hint_8300d443_u_keb1f9046__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52__nm_init() -> Arc<String> {
return Arc::new(String::from(" alone would let "));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52() -> Arc<String> { __nm_konst(4578248167677369918u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52", k_strata_kernel_query_plan_plan_hint_8300d443_u_kf097fa52__nm_init) }

fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0__nm_init() -> Arc<String> {
return Arc::new(String::from("ordering by $created_at"));
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0() -> Arc<String> { __nm_konst(5774137478297970017u64, "k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0", k_strata_kernel_query_plan_plan_hint_8300d443_u_kfd553bd0__nm_init) }

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut x_7: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut r_13: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut x_14: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut v_15: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_23: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut x_29: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_37: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_38: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_40: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_41: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_42: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut v_46: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_47: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_48: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_49: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_50: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_51: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_52: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_53: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut v_54: Arc<String> = Arc::new(String::new());
let mut t_55: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut r_57: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_58: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_59: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_60: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_61: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_62: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_63: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_64: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut x_65: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_66: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_67: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut v_71: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_72: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_73: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_74: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_75: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_76: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_77: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_78: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut v_81: Arc<String> = Arc::new(String::new());
let mut r_82: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_83: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_84: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_85: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_86: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_87: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_88: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut x_89: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_90: Arc<String> = Arc::new(String::new());
let mut r_91: Arc<String> = Arc::new(String::new());
let mut v_92: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_93: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_94: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: u8 = 0u8;
let mut t_97: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_98: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_99: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_100: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_101: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_102: u64 = 0u64;
let mut t_103: u64 = 0u64;
let mut t_105: u8 = 0u8;
let mut r_106: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut x_107: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_108: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_109: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_110: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_111: u64 = 0u64;
let mut t_112: u64 = 0u64;
let mut v_114: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_115: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_116: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_117: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_118: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_119: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_120: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_121: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_122: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_123: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut v_127: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_128: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_129: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_130: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_131: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut v_132: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut r_133: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_134: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_135: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_136: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_137: u64 = 0u64;
let mut t_138: u64 = 0u64;
let mut v_140: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_141: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_142: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_143: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_144: Tstd_Tuple2_3e60253a = Tstd_Tuple2_3e60253a::__nm_zero();
let mut r_145: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut x_146: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_147: Big = Big::default();
let mut t_148: Big = Big::default();
let mut t_149: u8 = 0u8;
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_158: u8 = 0u8;
let mut t_159: u8 = 0u8;
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_165: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_166: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_167: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_168: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut r_169: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_170: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_171: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_172: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_173: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_174: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_175: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_176: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_177: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_178: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_179: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_180: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut r_187: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut x_188: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_189: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_190: Arc<String> = Arc::new(String::new());
let mut t_191: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_192: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_193: Arc<String> = Arc::new(String::new());
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut r_197: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_198: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_199: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_200: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_201: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_202: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_203: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
x_0 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_1, x_0.clone());
if (t_2) != 0 {
r_203 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435();
} else {
t_3 = Big::S(0i64);
t_4 = __nm_beq(x_0, t_3);
if (t_4) != 0 {
r_13 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba();
} else {
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.f_4.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_query", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_7 = a1.f_4[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
t_8 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb();
t_9 = __nm_seq(&*{x_7.f_0.clone()}, &*{t_8});
t_10 = ((x_7.f_1.clone()) ^ (1u8));
t_11 = ((t_9) & (t_10));
if (t_11) != 0 {
r_12 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba();
} else {
r_12 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C1(x_7)) };
}
r_13 = r_12;
}
x_14 = r_13;
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
r_20 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6();
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31();
t_17 = __nm_cat(t_16, &*{v_15.f_0});
t_18 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c();
t_19 = __nm_cat(t_17, &*{t_18});
r_20 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_19)) };
}
_ => {
__nm_trap();
}
}
}
r_202 = r_20;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_23 = k_std_map_get_72d7be2b_u(t_22, a0.f_1, a1.f_1.clone());
{ let __nm_s = x_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_24 = a1.f_1.f_0;
t_25 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48();
t_26 = __nm_cat(t_24, &*{t_25});
r_201 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_26)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_27 = __f0;
t_28 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208();
x_29 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_21, t_28);
t_30 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65();
t_31 = t_30;
t_33 = 0u64;
t_34 = (x_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = x_29[__nm_ix(t_33)].clone();
t_36 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_32, a1.clone());
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_51a4190c::C0 => {
r_38 = t_31;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
v_37 = __f0;
r_38 = { let mut __t = t_31; let __v = v_37; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_31 = r_38;
t_33 = (t_33).wrapping_add(1u64);
}
x_39 = t_31;
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b0897ed0::C0 => {
t_40 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f();
t_41 = t_40;
t_43 = 0u64;
t_44 = (x_39.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = x_39[__nm_ix(t_43)].clone();
{ let __nm_s = t_42.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_46 = __f0;
{ let __nm_s = t_41.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_47 = k_strata_kernel_query_plan_indexable_e8945287_u(v_27.clone(), t_42.f_0);
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_48 = __f0;
t_49 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_46)) };
t_50 = k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00();
t_51 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_48.f_0, f_1: t_49, f_2: t_50 };
t_52 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_51)) };
t_53 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_52)) };
r_58 = Tstd_Tuple2_1aab4c24 { f_0: t_53, f_1: t_41.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_54 = __f0;
t_55 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41();
{ let __nm_s = t_41.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_54)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_56 = __f0.clone();
r_57 = t_41.f_1;
}
_ => {
__nm_trap();
}
}
}
r_58 = Tstd_Tuple2_1aab4c24 { f_0: t_55, f_1: r_57 };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_59 = __f0.clone();
r_60 = t_41;
}
_ => {
__nm_trap();
}
}
}
r_64 = r_60;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_61 = __f0;
r_64 = t_41;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_62 = __f0;
v_63 = __f1;
r_64 = t_41;
}
_ => {
__nm_trap();
}
}
}
t_41 = r_64;
t_43 = (t_43).wrapping_add(1u64);
}
x_65 = t_41;
t_66 = x_65;
t_68 = 0u64;
t_69 = (x_39.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = x_39[__nm_ix(t_68)].clone();
{ let __nm_s = t_67.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_71 = __f0;
r_88 = t_66;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_72 = __f0;
{ let __nm_s = t_66.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_73 = k_strata_kernel_query_plan_indexable_e8945287_u(v_27.clone(), t_67.f_0);
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_74 = __f0;
t_75 = k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00();
t_76 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_74.f_0, f_1: v_72, f_2: t_75 };
t_77 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_76)) };
t_78 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_77)) };
r_83 = Tstd_Tuple2_1aab4c24 { f_0: t_78, f_1: t_66.f_1 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_79 = __f0;
t_80 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41();
{ let __nm_s = t_66.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_82 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_79)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_81 = __f0.clone();
r_82 = t_66.f_1;
}
_ => {
__nm_trap();
}
}
}
r_83 = Tstd_Tuple2_1aab4c24 { f_0: t_80, f_1: r_82 };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_84 = __f0.clone();
r_85 = t_66;
}
_ => {
__nm_trap();
}
}
}
r_88 = r_85;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_86 = __f0;
v_87 = __f1;
r_88 = t_66;
}
_ => {
__nm_trap();
}
}
}
t_66 = r_88;
t_68 = (t_68).wrapping_add(1u64);
}
x_89 = t_66;
{ let __nm_s = x_89.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d2b4fbd::C0 => {
{ let __nm_s = x_89.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_91 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_90 = __f0;
r_91 = v_90;
}
_ => {
__nm_trap();
}
}
}
r_93 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(r_91)) };
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_92 = __f0;
r_93 = v_92;
}
_ => {
__nm_trap();
}
}
}
r_200 = r_93;
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
v_94 = __f0;
t_95 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb();
t_96 = __nm_seq(&*{v_94.f_0.clone()}, &*{t_95});
if (t_96) != 0 {
r_199 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912();
} else {
t_97 = k_strata_kernel_query_plan_indexable_e8945287_u(v_27.clone(), v_94.f_0.clone());
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_98 = __f0;
t_99 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db();
t_100 = t_99;
t_102 = 0u64;
t_103 = (x_39.len() as u64);
'l_L_104: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_102) >= (t_103)) as u8)) != 0 {
break 'l_L_104;
} else {
}
t_101 = x_39[__nm_ix(t_102)].clone();
t_105 = __nm_seq(&*{t_101.f_0}, &*{v_94.f_0.clone()});
if (t_105) != 0 {
r_106 = { let mut __t = t_100; let __v = t_101.f_1; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
} else {
r_106 = t_100;
}
t_100 = r_106;
t_102 = (t_102).wrapping_add(1u64);
}
x_107 = t_100;
t_108 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396();
t_109 = t_108;
t_111 = 0u64;
t_112 = (x_107.len() as u64);
'l_L_113: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_111) >= (t_112)) as u8)) != 0 {
break 'l_L_113;
} else {
}
t_110 = x_107[__nm_ix(t_111)].clone();
{ let __nm_s = t_109.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_114 = __f0;
r_118 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(v_114)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_115 = __f0;
r_118 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396();
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_116 = __f0;
v_117 = __f1;
r_118 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396();
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_119 = __f0.clone();
r_120 = t_109;
}
_ => {
__nm_trap();
}
}
}
t_109 = r_120;
t_111 = (t_111).wrapping_add(1u64);
}
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e957be88::C0 => {
t_121 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a();
t_122 = t_121;
t_124 = 0u64;
t_125 = (x_107.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = x_107[__nm_ix(t_124)].clone();
{ let __nm_s = t_122.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8ae6517::C0 => {
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_127 = __f0;
r_131 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a();
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_128 = __f0;
r_131 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C1(v_128)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_129 = __f0;
v_130 = __f1;
r_131 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a();
}
_ => {
__nm_trap();
}
}
}
r_133 = r_131;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
v_132 = __f0.clone();
r_133 = t_122;
}
_ => {
__nm_trap();
}
}
}
t_122 = r_133;
t_124 = (t_124).wrapping_add(1u64);
}
{ let __nm_s = t_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d8ae6517::C0 => {
t_134 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c();
t_135 = t_134;
t_137 = 0u64;
t_138 = (x_107.len() as u64);
'l_L_139: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_137) >= (t_138)) as u8)) != 0 {
break 'l_L_139;
} else {
}
t_136 = x_107[__nm_ix(t_137)].clone();
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_140 = __f0;
r_145 = t_135;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_141 = __f0;
r_145 = t_135;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_142 = __f0;
v_143 = __f1;
t_144 = Tstd_Tuple2_3e60253a { f_0: v_142, f_1: v_143 };
r_145 = { let mut __t = t_135; let __v = t_144; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_135 = r_145;
t_137 = (t_137).wrapping_add(1u64);
}
x_146 = t_135;
t_147 = __nm_bofu((((x_146.len() as u64)) as u128));
t_148 = Big::S(0i64);
t_149 = __nm_beq(t_147, t_148);
if (t_149) != 0 {
t_150 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556();
t_151 = __nm_cat(t_150, &*{v_94.f_0.clone()});
t_152 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558();
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = __nm_cat(t_153, &*{v_94.f_0.clone()});
t_155 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55();
t_156 = __nm_cat(t_154, &*{t_155});
r_169 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_156)) };
} else {
t_157 = v_98.f_1.f_2;
t_158 = k_strata_kernel_query_plan_rangeable_fa804c60(t_157);
t_159 = ((t_158) ^ (1u8));
if (t_159) != 0 {
t_160 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60();
t_161 = __nm_cat(t_160, &*{v_94.f_0.clone()});
t_162 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e();
t_163 = __nm_cat(t_161, &*{t_162});
r_168 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_163)) };
} else {
t_164 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C3(x_146)) };
t_165 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_94.f_1.clone())) };
t_166 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_98.f_0, f_1: t_164, f_2: t_165 };
t_167 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_166)) };
r_168 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_167)) };
}
r_169 = r_168;
}
r_174 = r_169;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
v_170 = __f0;
t_171 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_94.f_1.clone())) };
t_172 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_98.f_0, f_1: v_170, f_2: t_171 };
t_173 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_172)) };
r_174 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_173)) };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_174;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_175 = __f0;
t_176 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_175)) };
t_177 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(v_94.f_1.clone())) };
t_178 = Tstrata_kernel_query_plan_IndexPlan { f_0: v_98.f_0, f_1: t_176, f_2: t_177 };
t_179 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_178)) };
r_180 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_179)) };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_180;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_181 = __f0;
t_182 = k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556();
t_183 = __nm_cat(t_182, &*{v_94.f_0.clone()});
t_184 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = __nm_cat(t_185, &*{v_181});
r_187 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_186)) };
}
_ => {
__nm_trap();
}
}
}
x_188 = r_187;
{ let __nm_s = x_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e38d6b4c::C0(__f0) => {
v_189 = __f0;
r_198 = v_189;
}
__nm_Tstrata_types_Result_e38d6b4c::C1(__f0) => {
v_190 = __f0;
t_191 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_27, x_39, v_94);
{ let __nm_s = t_191;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
v_192 = __f0;
r_197 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(v_192)) };
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
v_193 = __f0;
t_194 = k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993();
t_195 = __nm_cat(v_190, &*{t_194});
t_196 = __nm_cat(t_195, &*{v_193});
r_197 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_196)) };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_197;
}
_ => {
__nm_trap();
}
}
}
r_199 = r_198;
}
r_200 = r_199;
}
_ => {
__nm_trap();
}
}
}
r_201 = r_200;
}
_ => {
__nm_trap();
}
}
}
r_202 = r_201;
}
_ => {
__nm_trap();
}
}
}
r_203 = r_202;
}
return r_203;
}

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396__nm_init() -> Tstd_Option_e957be88 {
return Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396() -> Tstd_Option_e957be88 { __nm_konst(3925861547904108946u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396", k_strata_kernel_query_plan_plan_query_4ad84954_u_k058d2396__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init() -> Arc<Vec<Tstd_Tuple2_3e60253a>> {
return Arc::new(Vec::<Tstd_Tuple2_3e60253a>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c() -> Arc<Vec<Tstd_Tuple2_3e60253a>> { __nm_konst(2871968160684515984u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c", k_strata_kernel_query_plan_plan_query_4ad84954_u_k12a80f7c__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::new(String::from("it orders by the record id descending, and an index serves the id ascending")))) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912() -> Tstrata_kernel_query_plan_QueryPlan { __nm_konst(3923712019375400614u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912", k_strata_kernel_query_plan_plan_query_4ad84954_u_k19a73912__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556__nm_init() -> Arc<String> {
return Arc::new(String::from("it orders by "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556() -> Arc<String> { __nm_konst(2398541057876474765u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556", k_strata_kernel_query_plan_plan_query_4ad84954_u_k1e3de556__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb__nm_init() -> Arc<String> {
return Arc::new(String::from("$id"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb() -> Arc<String> { __nm_konst(6270156455959939260u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb", k_strata_kernel_query_plan_plan_query_4ad84954_u_k2451ecfb__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55__nm_init() -> Arc<String> {
return Arc::new(String::from(" at its top level, and an index serves the field it orders by"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55() -> Arc<String> { __nm_konst(4298849640192511979u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55", k_strata_kernel_query_plan_plan_query_4ad84954_u_k33973b55__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e__nm_init() -> Arc<String> {
return Arc::new(String::from(" with <, <=, > or >=, and the index orders only integer and time fields (text longer than 240 bytes has no index key, and references and truth values have no order)"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e() -> Arc<String> { __nm_konst(16790421063110857778u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e", k_strata_kernel_query_plan_plan_query_4ad84954_u_k33e21a0e__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae__nm_init() -> Arc<String> {
return Arc::new(String::from("its filter has no condition `field == value` or `field in list` at its top level, which is what an index serves in record id order"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae() -> Arc<String> { __nm_konst(1156486626179001537u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae", k_strata_kernel_query_plan_plan_query_4ad84954_u_k4103a7ae__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba__nm_init() -> Tstd_Option_b0897ed0 {
return Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba() -> Tstd_Option_b0897ed0 { __nm_konst(3084957403046842534u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba", k_strata_kernel_query_plan_plan_query_4ad84954_u_k41deacba__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60__nm_init() -> Arc<String> {
return Arc::new(String::from("it compares "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60() -> Arc<String> { __nm_konst(12779571293241655159u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60", k_strata_kernel_query_plan_plan_query_4ad84954_u_k5568de60__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(16974388560579137928u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208", k_strata_kernel_query_plan_plan_query_4ad84954_u_k593d8208__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init() -> Arc<Vec<Tstd_Tuple2_059acdc9>> {
return Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65() -> Arc<Vec<Tstd_Tuple2_059acdc9>> { __nm_konst(10645297831612055449u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65", k_strata_kernel_query_plan_plan_query_4ad84954_u_k68a1bf65__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558__nm_init() -> Arc<String> {
return Arc::new(String::from(", but its filter has no condition on "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558() -> Arc<String> { __nm_konst(7226809442799656562u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558", k_strata_kernel_query_plan_plan_query_4ad84954_u_k7f8b1558__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6() -> Tstrata_kernel_query_plan_QueryPlan { __nm_konst(17834589227432568463u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6", k_strata_kernel_query_plan_plan_query_4ad84954_u_k8de87ad6__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init() -> Tstrata_kernel_query_plan_QueryPlan {
return Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::new(String::from("it orders by more than one key, and an index serves an order by one field or by the record id")))) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435() -> Tstrata_kernel_query_plan_QueryPlan { __nm_konst(8263549564133854112u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435", k_strata_kernel_query_plan_plan_query_4ad84954_u_k8f8ad435__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not an object type"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48() -> Arc<String> { __nm_konst(10128981730643328382u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48", k_strata_kernel_query_plan_plan_query_4ad84954_u_k97323c48__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c__nm_init() -> Arc<String> {
return Arc::new(String::from(": a record without a value of the field takes part in the order, and the index holds no entry for a missing value"));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c() -> Arc<String> { __nm_konst(4622868717849915286u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c", k_strata_kernel_query_plan_plan_query_4ad84954_u_k9746643c__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00__nm_init() -> Tstrata_kernel_query_plan_PlanOrder {
return Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00() -> Tstrata_kernel_query_plan_PlanOrder { __nm_konst(14453841488675462991u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00", k_strata_kernel_query_plan_plan_query_4ad84954_u_ka51e2b00__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41__nm_init() -> Tstd_Option_4d2b4fbd {
return Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41() -> Tstd_Option_4d2b4fbd { __nm_konst(4333579400175820523u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41", k_strata_kernel_query_plan_plan_query_4ad84954_u_kb8805b41__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd() -> Arc<String> { __nm_konst(7218821337757620806u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd", k_strata_kernel_query_plan_plan_query_4ad84954_u_kc1b480bd__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f__nm_init() -> Tstd_Tuple2_1aab4c24 {
let mut t_0: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
t_1 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstd_Tuple2_1aab4c24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f() -> Tstd_Tuple2_1aab4c24 { __nm_konst(2938942757940798482u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f", k_strata_kernel_query_plan_plan_query_4ad84954_u_kc8a1801f__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> {
return Arc::new(Vec::<Tstrata_kernel_query_plan_Atom>::new());
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db() -> Arc<Vec<Tstrata_kernel_query_plan_Atom>> { __nm_konst(3845321005868145028u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db", k_strata_kernel_query_plan_plan_query_4ad84954_u_kdc0a66db__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993__nm_init() -> Arc<String> {
return Arc::new(String::from("; and "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993() -> Arc<String> { __nm_konst(14159320366379398721u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993", k_strata_kernel_query_plan_plan_query_4ad84954_u_kdf115993__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a__nm_init() -> Tstd_Option_d8ae6517 {
return Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) };
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a() -> Tstd_Option_d8ae6517 { __nm_konst(4974336510574103033u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a", k_strata_kernel_query_plan_plan_query_4ad84954_u_kf510782a__nm_init) }

fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31__nm_init() -> Arc<String> {
return Arc::new(String::from("it has no filter and orders by "));
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31() -> Arc<String> { __nm_konst(11998047929315700031u64, "k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31", k_strata_kernel_query_plan_plan_query_4ad84954_u_kff908f31__nm_init) }

pub fn k_strata_kernel_query_plan_rangeable_fa804c60(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_query_plan_scalar_669f4979(mut a0: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0;
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_5 = __f0;
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_types_Check>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_QueryId>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_QueryId>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: u8 = 0u8;
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_23: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_24: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_27: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_28: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_29: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_30: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_31: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_32: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_33: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_34: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_35: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_36: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_37: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_38: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_39: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_44: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_45: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_46: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_47: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_48: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_49: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_50: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_51: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: u8 = 0u8;
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_70: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_71: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_72: Arc<String> = Arc::new(String::new());
let mut v_73: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_74: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_88: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_92: Arc<String> = Arc::new(String::new());
let mut v_93: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_94: Arc<String> = Arc::new(String::new());
let mut v_95: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_96: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_97: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_98: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_99: Arc<Vec<Tstrata_types_QueryId>> = Arc::new(Vec::new());
let mut x_100: Tstd_Set_c7d60269 = Tstd_Set_c7d60269::__nm_zero();
let mut t_101: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_102: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_104: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut t_105: u64 = 0u64;
let mut t_106: u64 = 0u64;
let mut x_108: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_109: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_112: u8 = 0u8;
let mut t_113: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_114: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_115: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_116: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_117: u8 = 0u8;
let mut t_118: u8 = 0u8;
let mut t_119: u8 = 0u8;
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: u32 = 0u32;
let mut t_129: Big = Big::default();
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_144: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_145: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a2.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.query_plan.scan_warnings");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a2[__nm_ix(t_4)].clone();
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_9 = __f0;
v_10 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
v_16 = __f5;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0;
v_25 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_26 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_27 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_28 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_29 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_30 = __f0;
r_99 = { let mut __t = t_2; let __v = v_30.f_0; __nm_push("strata.kernel.query_plan.scan_warnings", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_31 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_32 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_33 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_34 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_35 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_36 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_37 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_38 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_39 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_40 = __f0;
v_41 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_42 = __f0;
v_43 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_44 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_45 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_46 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_47 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_48 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_49 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_50 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_51 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_54 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_55 = __f0;
v_56 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_57 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_60 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_61 = __f0;
v_62 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_63 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_66 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_67 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_68 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_69 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_70 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_71 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_72 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_73 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_74 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_75 = __f0;
v_76 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_77 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_78 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
v_85 = __f3;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_86 = __f0;
v_87 = __f1;
v_88 = __f2;
v_89 = __f3;
v_90 = __f4;
v_91 = __f5;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_94 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_95 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_96 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_97 = __f0;
r_99 = t_2;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_98 = __f0;
r_99 = t_2;
}
_ => {
__nm_trap();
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
if ((((t_105) >= (t_106)) as u8)) != 0 {
break 'l_L_107;
} else {
}
t_104 = t_101[__nm_ix(t_105)].clone();
x_108 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a1.clone(), t_104.f_1.clone());
{ let __nm_s = x_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_145 = t_103;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_109 = __f0;
r_145 = t_103;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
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
t_120 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e();
t_121 = t_104.f_0.f_0.clone();
t_122 = __nm_cat(t_120, &*{t_121});
t_123 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e();
t_124 = t_104.f_0.f_0;
t_125 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81();
t_126 = t_104.f_1.f_1.clone();
t_127 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2();
t_128 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_129 = __nm_bofu(((t_128) as u128));
t_130 = __nm_bdec(t_129);
t_131 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30();
t_132 = k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5();
t_133 = k_strata_kernel_query_plan_plan_hint_8300d443_u(a1.clone(), t_104.f_1);
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = __nm_cat(v_110, &*{t_134});
t_136 = __nm_cat(t_131, &*{t_135});
t_137 = __nm_cat(t_130, &*{t_136});
t_138 = __nm_cat(t_127, &*{t_137});
t_139 = __nm_cat(t_126.f_0, &*{t_138});
t_140 = __nm_cat(t_125, &*{t_139});
t_141 = __nm_cat(t_124, &*{t_140});
t_142 = __nm_cat(t_123, &*{t_141});
t_143 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_122, t_142);
r_144 = { let mut __t = t_103; let __v = t_143; __nm_push("strata.kernel.query_plan.scan_warnings", &mut __t, __v); __t };
} else {
r_144 = t_103;
}
r_145 = r_144;
}
_ => {
__nm_trap();
}
}
}
t_103 = r_145;
t_105 = (t_105).wrapping_add(1u64);
}
return t_103;
}

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195__nm_init() -> Arc<Vec<Tstrata_types_QueryId>> {
return Arc::new(Vec::<Tstrata_types_QueryId>::new());
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195() -> Arc<Vec<Tstrata_types_QueryId>> { __nm_konst(11990501063540694768u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k11f54195__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30__nm_init() -> Arc<String> {
return Arc::new(String::from(" records, because "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30() -> Arc<String> { __nm_konst(5404779533262855574u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k46d5bc30__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2__nm_init() -> Arc<String> {
return Arc::new(String::from(", which reads every record of the type and is refused above "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2() -> Arc<String> { __nm_konst(8032635407386665559u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k997acba2__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e__nm_init() -> Arc<String> {
return Arc::new(String::from("query-plan:"));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e() -> Arc<String> { __nm_konst(15014928911895776485u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_k9df0a05e__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e__nm_init() -> Arc<String> {
return Arc::new(String::from("warning: query "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e() -> Arc<String> { __nm_konst(8027208047977638128u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ka404716e__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81__nm_init() -> Arc<String> {
return Arc::new(String::from(" is served by a scan of "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81() -> Arc<String> { __nm_konst(8222043140168271551u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kb331be81__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(1822024876870120793u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_kd06432c9__nm_init) }

fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5__nm_init() -> Arc<String> {
return Arc::new(String::from(". To serve it from an index: "));
}

pub fn k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5() -> Arc<String> { __nm_konst(6038495217503405410u64, "k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5", k_strata_kernel_query_plan_scan_warnings_468c5c83_u_ke4f3a1e5__nm_init) }

