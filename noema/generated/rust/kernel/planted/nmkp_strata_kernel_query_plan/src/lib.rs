#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_3::*;
use nmkp_std_char_cyc_4::*;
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
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_query_plan_Atom,
}

impl Tstd_Tuple2_059acdc9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_059acdc9 { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) } } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_query_plan_Operand {
C0(Tstrata_types_Value),
C1(Arc<str>),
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
C2(Arc<str>, u8),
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
C2(Arc<str>),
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
C2(Arc<str>),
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
C1(Arc<str>),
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
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e4ffcd7d { pub v: Arc<__nm_Tstrata_types_Result_e4ffcd7d> }

impl Tstrata_types_Result_e4ffcd7d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(Tstrata_kernel_query_plan_IndexPlan { f_0: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_1: Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) })) }, f_2: Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) } })) } }
}

pub fn k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(mut a0: u8) -> Big {
return Big::S(240i64);
}

pub fn k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(mut a0: u8) -> Big {
return Big::S(16i64);
}

pub fn k_strata_kernel_query_plan_QueryPlan_is_sc_086c9319(mut a0: Tstrata_kernel_query_plan_QueryPlan) -> u8 {
let mut v_0: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut r_2: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_2 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_0 = __f0.clone();
r_2 = 0u8;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_1 = __f0.clone();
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
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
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
let mut v_33: Arc<str> = Arc::<str>::from("");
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
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut r_50: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_51: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_57: u8 = 0u8;
let mut v_58: i64 = 0i64;
let mut v_59: Arc<str> = Arc::<str>::from("");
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
let mut v_79: Arc<str> = Arc::<str>::from("");
let mut v_80: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut v_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_85: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_86: u8 = 0u8;
let mut t_87: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_88: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_89: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_90: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_91: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_94: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_95: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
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
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_117: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_127: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut r_128: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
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
let mut v_145: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_146: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_147: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_149: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_151: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_154: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_155: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_156: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C4 => {
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
x_14 = k_strata_kernel_query_plan_field_of_55b3a04b(v_12.clone());
x_15 = k_strata_kernel_query_plan_field_of_55b3a04b(v_13.clone());
{ let __nm_s = x_14;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = x_15;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_12, a1);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
r_31 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_18 = __f0.clone();
x_19 = k_strata_kernel_query_plan_flip_d1a56db3(v_11);
{ let __nm_s = x_19.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_20 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_18)) };
t_21 = Tstd_Tuple2_059acdc9 { f_0: v_16, f_1: t_20 };
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_21)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_30 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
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
v_33 = __f0.clone();
{ let __nm_s = x_15;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_34 = k_strata_kernel_query_plan_operand_of_00ddc466_u(v_13, a1);
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
r_48 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_35 = __f0.clone();
x_36 = v_11;
{ let __nm_s = x_36.clone();
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
t_37 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C0(v_35)) };
t_38 = Tstd_Tuple2_059acdc9 { f_0: v_33, f_1: t_37 };
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_38)) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_47 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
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
v_49 = __f0.clone();
r_50 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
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
r_156 = r_51;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
x_54 = k_strata_kernel_query_plan_field_of_55b3a04b(v_52);
{ let __nm_s = x_54;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_128 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0.clone();
{ let __nm_s = v_53;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_56 = __f0.clone();
{ let __nm_s = v_56;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_57 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_58 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_59 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_60 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_61 = __f0.clone();
r_77 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_62 = __f0.clone();
t_71 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
x_72 = k_std_array_all_5c74c297_u(t_71, v_62.clone());
if (x_72) != 0 {
t_73 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C1(v_62)) };
t_74 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_73)) };
t_75 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_74 };
r_76 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_75)) };
} else {
r_76 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_127 = r_77;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_83 = __f0.clone();
t_84 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_85 = a1.f_3.clone();
t_86 = k_std_set_has_d3ea80de_u(t_84, t_85, v_83.clone());
if (t_86) != 0 {
t_87 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C2(v_83)) };
t_88 = Tstrata_kernel_query_plan_Atom { v: Arc::new(__nm_Tstrata_kernel_query_plan_Atom::C1(t_87)) };
t_89 = Tstd_Tuple2_059acdc9 { f_0: v_55, f_1: t_88 };
r_90 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C1(t_89)) };
} else {
r_90 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
r_127 = r_90;
}
__nm_Tstrata_types_Expr::C4 => {
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_91 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_92 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_93 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_94 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_100 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_101 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_102 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_107 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_108 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_109 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
v_112 = __f2.clone();
v_113 = __f3.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_114 = __f0.clone();
v_115 = __f1.clone();
v_116 = __f2.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
v_119 = __f2.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_120 = __f0.clone();
v_121 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_124 = __f0.clone();
v_125 = __f1.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_126 = __f0.clone();
r_127 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
}
_ => {
__nm_trap();
}
}
}
r_156 = r_128;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_129 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_130 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_131 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_136 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_137 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_138 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
v_141 = __f2.clone();
v_142 = __f3.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
v_145 = __f2.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_146 = __f0.clone();
v_147 = __f1.clone();
v_148 = __f2.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_149 = __f0.clone();
v_150 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_153 = __f0.clone();
v_154 = __f1.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_155 = __f0.clone();
r_156 = Tstd_Option_51a4190c { v: Arc::new(__nm_Tstd_Option_51a4190c::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_156;
}

pub fn k_strata_kernel_query_plan_atom_of_85006c19_u_l_63(mut a0: Tstrata_types_Value) -> u8 {
let mut v_64: u8 = 0u8;
let mut v_65: i64 = 0i64;
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut v_67: i64 = 0i64;
let mut v_68: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_69: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_70: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_64 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_65 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_66 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_67 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_68 = __f0.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_69 = __f0.clone();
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
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_1 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(v_0)) };
r_74 = { let mut __t = a1; let __v = t_1; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
t_4 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(v_2, v_3)) };
r_74 = { let mut __t = a1; let __v = t_4; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
t_8 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C2(v_5, v_6, v_7)) };
r_74 = { let mut __t = a1; let __v = t_8; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C3(v_9)) };
r_74 = { let mut __t = a1; let __v = t_10; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C4 => {
t_11 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C4) };
r_74 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C5 => {
t_12 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C5) };
r_74 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_13 = __f0.clone();
t_14 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C6(v_13)) };
r_74 = { let mut __t = a1; let __v = t_14; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_15 = __f0.clone();
t_16 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C7(v_15)) };
r_74 = { let mut __t = a1; let __v = t_16; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_17 = __f0.clone();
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
v_23 = __f0.clone();
t_24 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C9(v_23)) };
r_74 = { let mut __t = a1; let __v = t_24; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
t_28 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C10(v_25, v_26, v_27)) };
r_74 = { let mut __t = a1; let __v = t_28; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C11(v_29, v_30)) };
r_74 = { let mut __t = a1; let __v = t_31; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_32 = __f0.clone();
t_33 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C12(v_32)) };
r_74 = { let mut __t = a1; let __v = t_33; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_34 = __f0.clone();
t_35 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C13(v_34)) };
r_74 = { let mut __t = a1; let __v = t_35; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_36 = __f0.clone();
t_37 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C14(v_36)) };
r_74 = { let mut __t = a1; let __v = t_37; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C15(v_38, v_39)) };
r_74 = { let mut __t = a1; let __v = t_40; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
t_43 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C16(v_41, v_42)) };
r_74 = { let mut __t = a1; let __v = t_43; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C17(v_44)) };
r_74 = { let mut __t = a1; let __v = t_45; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_46 = __f0.clone();
t_47 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C18(v_46)) };
r_74 = { let mut __t = a1; let __v = t_47; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_48 = __f0.clone();
t_49 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C19(v_48)) };
r_74 = { let mut __t = a1; let __v = t_49; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
v_52 = __f2.clone();
v_53 = __f3.clone();
t_54 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C20(v_50, v_51, v_52, v_53)) };
r_74 = { let mut __t = a1; let __v = t_54; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
v_57 = __f2.clone();
t_58 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C21(v_55, v_56, v_57)) };
r_74 = { let mut __t = a1; let __v = t_58; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
v_61 = __f2.clone();
t_62 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C22(v_59, v_60, v_61)) };
r_74 = { let mut __t = a1; let __v = t_62; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
t_65 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C23(v_63, v_64)) };
r_74 = { let mut __t = a1; let __v = t_65; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
t_68 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C24(v_66, v_67)) };
r_74 = { let mut __t = a1; let __v = t_68; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
t_71 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C25(v_69, v_70)) };
r_74 = { let mut __t = a1; let __v = t_71; __nm_push("strata.kernel.query_plan.conjuncts", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_72 = __f0.clone();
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

pub fn k_strata_kernel_query_plan_describe_e06a09b4(mut a0: Tstrata_kernel_query_plan_QueryPlan) -> Arc<str> {
let mut v_0: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_1: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_2: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: u8 = 0u8;
let mut t_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: u8 = 0u8;
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_16 = Arc::<str>::from("a window of the type in record id order");
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_2.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_PlanOrder::C0 => {
t_2 = v_0.f_0.clone();
t_3 = t_2.f_0.clone();
r_14 = __nm_cat(&*(Arc::<str>::from("the index of ")), &*(t_3));
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C1(__f0) => {
v_4 = __f0.clone();
t_5 = v_0.f_0.clone();
t_6 = t_5.f_0.clone();
r_14 = __nm_cat(&*(Arc::<str>::from("the index of ")), &*(t_6));
}
__nm_Tstrata_kernel_query_plan_PlanOrder::C2(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
t_9 = v_0.f_0.clone();
t_10 = t_9.f_0.clone();
t_11 = __nm_cat(&*(v_7), &*(Arc::<str>::from(")")));
t_12 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_11));
t_13 = __nm_cat(&*(t_10), &*(t_12));
r_14 = __nm_cat(&*(Arc::<str>::from("the pair index (")), &*(t_13));
}
_ => {
__nm_trap();
}
}
}
r_16 = r_14;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_15 = __f0.clone();
r_16 = Arc::<str>::from("a scan");
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_query_plan_field_of_55b3a04b(mut a0: Tstrata_types_Expr) -> Tstd_Option_ac72a09a {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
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
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C4 => {
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_16 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_17 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_18 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_23 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_24 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_25 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
v_29 = __f3.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_42 = __f0.clone();
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_query_plan_filter_access_441a7a56_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Option_661ee55f) -> Tstrata_kernel_query_plan_FilterAccess {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_16: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_17: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_18: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_21: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_26: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_27: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_28: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_29: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_30: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_31: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_34: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut t_38: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_39: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_40: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_41: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_42: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_43: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_45: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut t_49: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_50: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_51: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_52: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_53: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_54: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_55: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_56: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut t_57: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut t_58: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_64: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_65: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_66: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_67: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut t_68: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut v_69: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_70: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
let mut v_77: u8 = 0u8;
let mut t_78: u8 = 0u8;
let mut v_79: i64 = 0i64;
let mut t_80: u8 = 0u8;
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut t_82: u8 = 0u8;
let mut v_83: i64 = 0i64;
let mut t_84: u8 = 0u8;
let mut v_85: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_86: u8 = 0u8;
let mut v_87: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_88: u8 = 0u8;
let mut r_89: u8 = 0u8;
let mut x_90: u8 = 0u8;
let mut t_91: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_92: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_93: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_94: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_95: u64 = 0u64;
let mut t_96: u64 = 0u64;
let mut v_98: u8 = 0u8;
let mut v_99: i64 = 0i64;
let mut v_100: Arc<str> = Arc::<str>::from("");
let mut v_101: i64 = 0i64;
let mut v_102: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_103: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_104: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_105: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_106: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_107: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut t_110: u8 = 0u8;
let mut t_111: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_114: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_115: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_116: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_117: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_118: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_119: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_120: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_121: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_122: u8 = 0u8;
let mut t_123: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut v_127: u8 = 0u8;
let mut t_128: u8 = 0u8;
let mut v_129: i64 = 0i64;
let mut t_130: u8 = 0u8;
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut t_132: u8 = 0u8;
let mut v_133: i64 = 0i64;
let mut t_134: u8 = 0u8;
let mut v_135: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_136: u8 = 0u8;
let mut v_137: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_138: u8 = 0u8;
let mut r_139: u8 = 0u8;
let mut x_140: u8 = 0u8;
let mut t_141: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_142: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_144: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_145: u64 = 0u64;
let mut t_146: u64 = 0u64;
let mut v_148: u8 = 0u8;
let mut v_149: i64 = 0i64;
let mut v_150: Arc<str> = Arc::<str>::from("");
let mut v_151: i64 = 0i64;
let mut v_152: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_153: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_154: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_155: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_156: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_157: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut t_158: Big = Big::default();
let mut t_159: Big = Big::default();
let mut t_160: u8 = 0u8;
let mut t_161: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_162: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_163: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_164: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_165: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_166: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_169: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_170: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_171: u8 = 0u8;
let mut v_172: i64 = 0i64;
let mut v_173: Arc<str> = Arc::<str>::from("");
let mut v_174: i64 = 0i64;
let mut v_175: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_176: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_177: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_178: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_179: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_180: u8 = 0u8;
let mut t_181: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_182: u64 = 0u64;
let mut t_183: u64 = 0u64;
let mut v_185: u8 = 0u8;
let mut t_186: u8 = 0u8;
let mut v_187: i64 = 0i64;
let mut t_188: u8 = 0u8;
let mut v_189: Arc<str> = Arc::<str>::from("");
let mut t_190: u8 = 0u8;
let mut v_191: i64 = 0i64;
let mut t_192: u8 = 0u8;
let mut v_193: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_194: u8 = 0u8;
let mut v_195: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_196: u8 = 0u8;
let mut r_197: u8 = 0u8;
let mut x_198: u8 = 0u8;
let mut t_199: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_200: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_201: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_202: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_203: u64 = 0u64;
let mut t_204: u64 = 0u64;
let mut v_206: u8 = 0u8;
let mut v_207: i64 = 0i64;
let mut v_208: Arc<str> = Arc::<str>::from("");
let mut v_209: i64 = 0i64;
let mut v_210: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_211: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_212: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut x_213: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_214: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut x_215: Tstd_Set_254f2e53 = Tstd_Set_254f2e53::__nm_zero();
let mut t_216: Big = Big::default();
let mut t_217: Big = Big::default();
let mut t_218: u8 = 0u8;
let mut t_219: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_220: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_221: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_222: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_223: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut r_224: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_225: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut r_226: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_227: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_228: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_229: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_230: Arc<str> = Arc::<str>::from("");
let mut r_231: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_232: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_233: Tstd_Option_6916384a = Tstd_Option_6916384a::__nm_zero();
let mut v_234: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_235: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_236: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut r_237: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
t_0 = a1.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_237 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_1.clone();
t_4 = a1.f_1.clone();
t_5 = k_std_map_get_72d7be2b_u(t_2, t_3, t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_236 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0.clone();
t_7 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_8 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_1, t_7);
t_9 = Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
t_15 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_11, a1.clone());
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_51a4190c::C0 => {
r_17 = t_10;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
v_16 = __f0.clone();
r_17 = { let mut __t = t_10; let __v = v_16; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_17;
t_12 = (t_12).wrapping_add(1u64);
}
x_18 = t_10;
t_19 = Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
t_20 = t_19;
t_22 = 0u64;
t_23 = (x_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = x_18[__nm_ix(t_22)].clone();
t_25 = t_21.f_1.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_26 = __f0.clone();
r_30 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_27 = __f0.clone();
r_30 = t_20;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_30 = t_20;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_30;
t_22 = (t_22).wrapping_add(1u64);
}
x_31 = t_20;
t_32 = Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
t_33 = t_32;
t_35 = 0u64;
t_36 = (x_18.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = x_18[__nm_ix(t_35)].clone();
t_38 = t_34.f_1.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_39 = __f0.clone();
r_43 = { let mut __t = t_33; let __v = t_34; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_40 = __f0.clone();
r_43 = t_33;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_43 = t_33;
}
_ => {
__nm_trap();
}
}
}
t_33 = r_43;
t_35 = (t_35).wrapping_add(1u64);
}
t_44 = t_33;
t_46 = 0u64;
t_47 = (x_18.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = x_18[__nm_ix(t_46)].clone();
t_49 = t_45.f_1.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_50 = __f0.clone();
r_54 = t_44;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_51 = __f0.clone();
r_54 = { let mut __t = t_44; let __v = t_45; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_54 = t_44;
}
_ => {
__nm_trap();
}
}
}
t_44 = r_54;
t_46 = (t_46).wrapping_add(1u64);
}
x_55 = t_44;
t_56 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
t_57 = t_56;
t_59 = 0u64;
t_60 = (x_55.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = x_55[__nm_ix(t_59)].clone();
{ let __nm_s = t_57.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6916384a::C0 => {
t_62 = t_58.f_0.clone();
t_63 = k_strata_kernel_query_plan_indexable_e8945287_u(v_6.clone(), t_62);
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_64 = __f0.clone();
t_65 = t_58.f_1.clone();
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_66 = __f0.clone();
t_67 = k_strata_kernel_query_plan_operand_value_8b39809b_u(v_66, a2.clone(), a3.clone());
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
t_68 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C1) };
r_117 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_68)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_69 = __f0.clone();
t_70 = Arc::new(Vec::<Tstrata_types_Value>::new());
x_71 = { let mut __t = t_70; let __v = v_69; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
t_72 = 0u8;
t_74 = 0u64;
t_75 = (x_71.len() as u64);
'l_L_76: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
t_73 = x_71[__nm_ix(t_74)].clone();
if (t_72) != 0 {
r_89 = 1u8;
} else {
{ let __nm_s = t_73.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_88 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_77 = __f0.clone();
t_78 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_78) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_80) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_81 = __f0.clone();
t_82 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_82) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_83 = __f0.clone();
t_84 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_84) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_85 = __f0.clone();
t_86 = k_strata_kernel_query_plan_keyable_0352fa7a(t_73);
r_88 = ((t_86) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_87 = __f0.clone();
r_88 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
}
t_72 = r_89;
t_74 = (t_74).wrapping_add(1u64);
}
x_90 = t_72;
if (x_90) != 0 {
t_91 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_116 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_91)) };
} else {
t_92 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_93 = t_92;
t_95 = 0u64;
t_96 = (x_71.len() as u64);
'l_L_97: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
t_94 = x_71[__nm_ix(t_95)].clone();
{ let __nm_s = t_94.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_104 = t_93;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_98 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_99 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_100 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_101 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_102 = __f0.clone();
r_104 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_103 = __f0.clone();
r_104 = t_93;
}
_ => {
__nm_trap();
}
}
}
t_93 = r_104;
t_95 = (t_95).wrapping_add(1u64);
}
x_105 = t_93;
t_106 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_107 = k_std_set_of_array_d383da05_u(t_106, x_105);
t_108 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_109 = k_std_set_size_94ca06e5(x_107.clone());
t_110 = __nm_blt(t_108, t_109);
if (t_110) != 0 {
t_111 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_115 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_111)) };
} else {
t_112 = v_64.f_0.clone();
t_113 = k_std_set_elements_3363022d(x_107);
t_114 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(t_112, t_113)) };
r_115 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_114)) };
}
r_116 = r_115;
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
r_229 = r_117;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_118 = __f0.clone();
{ let __nm_s = v_118;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Probe::C0(__f0) => {
v_119 = __f0.clone();
r_226 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
}
__nm_Tstrata_kernel_query_plan_Probe::C1(__f0) => {
v_120 = __f0.clone();
x_121 = v_120;
t_122 = 0u8;
t_124 = 0u64;
t_125 = (x_121.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = x_121[__nm_ix(t_124)].clone();
if (t_122) != 0 {
r_139 = 1u8;
} else {
{ let __nm_s = t_123.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_138 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_127 = __f0.clone();
t_128 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_128) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_129 = __f0.clone();
t_130 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_130) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_131 = __f0.clone();
t_132 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_132) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_133 = __f0.clone();
t_134 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_134) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_135 = __f0.clone();
t_136 = k_strata_kernel_query_plan_keyable_0352fa7a(t_123);
r_138 = ((t_136) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_137 = __f0.clone();
r_138 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_138;
}
t_122 = r_139;
t_124 = (t_124).wrapping_add(1u64);
}
x_140 = t_122;
if (x_140) != 0 {
t_141 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_166 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_141)) };
} else {
t_142 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_143 = t_142;
t_145 = 0u64;
t_146 = (x_121.len() as u64);
'l_L_147: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_145) >= (t_146)) as u8)) != 0 {
break 'l_L_147;
} else {
}
t_144 = x_121[__nm_ix(t_145)].clone();
{ let __nm_s = t_144.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_154 = t_143;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_148 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_149 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_150 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_151 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_152 = __f0.clone();
r_154 = { let mut __t = t_143; let __v = t_144; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_153 = __f0.clone();
r_154 = t_143;
}
_ => {
__nm_trap();
}
}
}
t_143 = r_154;
t_145 = (t_145).wrapping_add(1u64);
}
x_155 = t_143;
t_156 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_157 = k_std_set_of_array_d383da05_u(t_156, x_155);
t_158 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_159 = k_std_set_size_94ca06e5(x_157.clone());
t_160 = __nm_blt(t_158, t_159);
if (t_160) != 0 {
t_161 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_165 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_161)) };
} else {
t_162 = v_64.f_0.clone();
t_163 = k_std_set_elements_3363022d(x_157);
t_164 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(t_162, t_163)) };
r_165 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_164)) };
}
r_166 = r_165;
}
r_226 = r_166;
}
__nm_Tstrata_kernel_query_plan_Probe::C2(__f0) => {
v_167 = __f0.clone();
t_168 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_169 = k_std_map_get_ede6dc89_u(t_168, a2.clone(), v_167);
{ let __nm_s = t_169;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_178 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_170 = __f0.clone();
{ let __nm_s = v_170;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_171 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_172 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_173 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_174 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_175 = __f0.clone();
r_177 = Arc::new(Vec::<Tstrata_types_Value>::new());
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_176 = __f0.clone();
r_177 = v_176;
}
_ => {
__nm_trap();
}
}
}
r_178 = r_177;
}
_ => {
__nm_trap();
}
}
}
x_179 = r_178;
t_180 = 0u8;
t_182 = 0u64;
t_183 = (x_179.len() as u64);
'l_L_184: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_182) >= (t_183)) as u8)) != 0 {
break 'l_L_184;
} else {
}
t_181 = x_179[__nm_ix(t_182)].clone();
if (t_180) != 0 {
r_197 = 1u8;
} else {
{ let __nm_s = t_181.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_196 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_185 = __f0.clone();
t_186 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_186) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_187 = __f0.clone();
t_188 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_188) ^ (1u8));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_189 = __f0.clone();
t_190 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_190) ^ (1u8));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_191 = __f0.clone();
t_192 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_192) ^ (1u8));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_193 = __f0.clone();
t_194 = k_strata_kernel_query_plan_keyable_0352fa7a(t_181);
r_196 = ((t_194) ^ (1u8));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_195 = __f0.clone();
r_196 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_197 = r_196;
}
t_180 = r_197;
t_182 = (t_182).wrapping_add(1u64);
}
x_198 = t_180;
if (x_198) != 0 {
t_199 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_224 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_199)) };
} else {
t_200 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_201 = t_200;
t_203 = 0u64;
t_204 = (x_179.len() as u64);
'l_L_205: loop {
__nm_tick("strata.kernel.query_plan.filter_access");
if ((((t_203) >= (t_204)) as u8)) != 0 {
break 'l_L_205;
} else {
}
t_202 = x_179[__nm_ix(t_203)].clone();
{ let __nm_s = t_202.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_212 = t_201;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_206 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_207 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_208 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_209 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_210 = __f0.clone();
r_212 = { let mut __t = t_201; let __v = t_202; __nm_push("strata.kernel.query_plan.filter_access", &mut __t, __v); __t };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_211 = __f0.clone();
r_212 = t_201;
}
_ => {
__nm_trap();
}
}
}
t_201 = r_212;
t_203 = (t_203).wrapping_add(1u64);
}
x_213 = t_201;
t_214 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
x_215 = k_std_set_of_array_d383da05_u(t_214, x_213);
t_216 = k_strata_kernel_query_plan_MAX_IN_VALUES_fa3459fc(0u8);
t_217 = k_std_set_size_94ca06e5(x_215.clone());
t_218 = __nm_blt(t_216, t_217);
if (t_218) != 0 {
t_219 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
r_223 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_219)) };
} else {
t_220 = v_64.f_0.clone();
t_221 = k_std_set_elements_3363022d(x_215);
t_222 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C2(t_220, t_221)) };
r_223 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C1(t_222)) };
}
r_224 = r_223;
}
r_226 = r_224;
}
__nm_Tstrata_kernel_query_plan_Probe::C3(__f0) => {
v_225 = __f0.clone();
r_226 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_229 = r_226;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_227 = __f0.clone();
v_228 = __f1.clone();
r_229 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_231 = r_229;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_230 = __f0.clone();
r_231 = Tstd_Option_6916384a { v: Arc::new(__nm_Tstd_Option_6916384a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_233 = r_231;
}
__nm_Tstd_Option_6916384a::C1(__f0) => {
v_232 = __f0.clone();
r_233 = t_57;
}
_ => {
__nm_trap();
}
}
}
t_57 = r_233;
t_59 = (t_59).wrapping_add(1u64);
}
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_6916384a::C0 => {
r_235 = Tstrata_kernel_query_plan_FilterAccess { v: Arc::new(__nm_Tstrata_kernel_query_plan_FilterAccess::C0) };
}
__nm_Tstd_Option_6916384a::C1(__f0) => {
v_234 = __f0.clone();
r_235 = v_234;
}
_ => {
__nm_trap();
}
}
}
r_236 = r_235;
}
_ => {
__nm_trap();
}
}
}
r_237 = r_236;
}
_ => {
__nm_trap();
}
}
}
return r_237;
}

pub fn k_strata_kernel_query_plan_flip_d1a56db3(mut a0: Tstrata_types_CmpOp) -> Tstrata_types_CmpOp {
let mut r_0: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_CmpOp::C0 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C0) };
}
__nm_Tstrata_types_CmpOp::C1 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C1) };
}
__nm_Tstrata_types_CmpOp::C2 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C4) };
}
__nm_Tstrata_types_CmpOp::C3 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C5) };
}
__nm_Tstrata_types_CmpOp::C4 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C2) };
}
__nm_Tstrata_types_CmpOp::C5 => {
r_0 = Tstrata_types_CmpOp { v: Arc::new(__nm_Tstrata_types_CmpOp::C3) };
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<str>) -> Tstrata_types_Result_567d44e7 {
let mut x_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: u32 = 0u32;
let mut t_9: u8 = 0u8;
let mut t_17: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut x_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_24: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_30: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_31: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_34: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_36: u64 = 0u64;
let mut v_37: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_38: u8 = 0u8;
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut r_41: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut r_45: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut r_47: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut r_48: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
x_0 = k_std_str_starts_with_27c40306_u(a1.clone(), Arc::<str>::from("$"));
if (x_0) != 0 {
t_1 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is a system attribute, which the record index does not hold")));
r_48 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_1)) };
} else {
x_2 = k_std_str_char_len_96e96389(a1.clone());
t_3 = Big::S(1i64);
t_4 = __nm_blt(x_2.clone(), t_3);
if (t_4) != 0 {
r_20 = 0u8;
} else {
t_5 = Big::S(64i64);
t_6 = __nm_blt(t_5, x_2);
if (t_6) != 0 {
r_19 = 0u8;
} else {
t_7 = Big::S(0i64);
t_8 = k_std_str_char_at_1cb2f1fd_u(a1.clone(), t_7);
t_9 = k_std_char_is_ascii_lower_bf9a6c9e(t_8);
if (t_9) != 0 {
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
x_21 = Tstrata_types_FieldId { f_0: a1.clone() };
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = a0.f_2.clone();
x_24 = k_std_map_get_57f6cd71_u(t_22, t_23, x_21.clone());
{ let __nm_s = x_24;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_25 = a0.f_0.clone();
t_26 = t_25.f_0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from(" is not a field of ")), &*(t_26));
t_28 = __nm_cat(&*(a1), &*(t_27));
r_45 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_28)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_29 = __f0.clone();
t_30 = v_29.f_6.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_31 = v_29.f_2.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_34 = __f0.clone();
r_38 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
r_38 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_38 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_38) != 0 {
t_39 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is a list field, whose index holds its items, not its value")));
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_39)) };
} else {
t_40 = Tstd_Tuple2_0a298ea2 { f_0: x_21, f_1: v_29 };
r_41 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C0(t_40)) };
}
r_44 = r_41;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_42 = __f0.clone();
t_43 = __nm_cat(&*(a1), &*(Arc::<str>::from(" has a read condition, and candidates taken from its index would show through the order and the page boundaries what a reader may not read")));
r_44 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_43)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
} else {
t_46 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is not a field name")));
r_47 = Tstrata_types_Result_567d44e7 { v: Arc::new(__nm_Tstrata_types_Result_567d44e7::C1(t_46)) };
}
r_48 = r_47;
}
return r_48;
}

pub fn k_strata_kernel_query_plan_indexable_e8945287_u_l_10(mut a0: u32) -> u8 {
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut r_15: u8 = 0u8;
let mut r_16: u8 = 0u8;
t_11 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_11) != 0 {
r_16 = 1u8;
} else {
t_12 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_12) != 0 {
r_15 = 1u8;
} else {
t_13 = k_std_char_code_b1b749bb(a0);
t_14 = Big::S(95i64);
r_15 = __nm_beq(t_13, t_14);
}
r_16 = r_15;
}
return r_16;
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
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_14: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_15: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_19: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_20: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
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
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_52: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_query_plan_scalar_669f4979(v_0.clone());
if (t_1) != 0 {
t_2 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C0(v_0)) };
r_3 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_2)) };
} else {
r_3 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
r_52 = r_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a1.f_3.clone();
t_12 = k_std_set_has_d3ea80de_u(t_10, t_11, v_9.clone());
if (t_12) != 0 {
t_13 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C1(v_9)) };
r_14 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_13)) };
} else {
r_14 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
r_52 = r_14;
}
__nm_Tstrata_types_Expr::C4 => {
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
t_15 = Tstrata_kernel_query_plan_Operand { v: Arc::new(__nm_Tstrata_kernel_query_plan_Operand::C2) };
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(t_15)) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_16 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_17 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_18 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_19 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_25 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_26 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_27 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_32 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_33 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_34 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
v_38 = __f3.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_51 = __f0.clone();
r_52 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_52;
}

pub fn k_strata_kernel_query_plan_operand_value_8b39809b_u(mut a0: Tstrata_kernel_query_plan_Operand, mut a1: Tstd_Map_7ba94ddd, mut a2: Tstd_Option_661ee55f) -> Tstd_Option_c822ccc5 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut x_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_12: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_13: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_14: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Operand::C0(__f0) => {
v_0 = __f0.clone();
r_14 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_0)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_ede6dc89_u(t_2, a1, v_1);
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_4 = __f0.clone();
r_5 = v_4;
}
_ => {
__nm_trap();
}
}
}
r_14 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_5)) };
}
__nm_Tstrata_kernel_query_plan_Operand::C2 => {
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_661ee55f::C0 => {
r_13 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_661ee55f::C1(__f0) => {
v_6 = __f0.clone();
{ let __nm_s = v_6;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_12 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_7)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
r_12 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_8)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_10)) };
r_12 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_11)) };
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
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_query_plan_orderable_1ea09936_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<str>) -> Tstrata_types_Result_6525f067 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_6: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_7: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_8: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_18: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_19: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_at")));
t_1 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$updated_at")));
t_2 = ((t_0) | (t_1));
if (t_2) != 0 {
r_19 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_3 = k_std_str_starts_with_27c40306_u(a1.clone(), Arc::<str>::from("$"));
if (t_3) != 0 {
t_4 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is a system attribute the pair index does not order by (it orders by $created_at, $updated_at and integer and time fields)")));
r_18 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_4)) };
} else {
t_5 = k_strata_kernel_query_plan_indexable_e8945287_u(a0, a1.clone());
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_1.clone();
t_8 = t_7.f_2.clone();
t_9 = k_strata_kernel_query_plan_rangeable_fa804c60(t_8);
if (t_9) != 0 {
r_15 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_10 = k_strata_kernel_query_plan_INDEX_KEY_BYTES_e1f318cf(0u8);
t_11 = __nm_bdec(t_10);
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" bytes has no key, and references and truth values have no order)")));
t_13 = __nm_cat(&*(Arc::<str>::from(" is not an integer or time field, and the pair index orders only integers and times (text longer than ")), &*(t_12));
t_14 = __nm_cat(&*(a1), &*(t_13));
r_15 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_14)) };
}
r_17 = r_15;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_16 = __f0.clone();
r_17 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_query_plan_pair_plan_12e77709_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Tstd_Tuple2_059acdc9>>, mut a2: Tstrata_types_OrderKey) -> Tstrata_types_Result_e4ffcd7d {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_2: u8 = 0u8;
let mut t_3: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_6: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_7: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_16: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_19: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_25: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_26: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_40: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_41: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_42: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_43: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_44: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut r_45: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_46: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_47: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut x_48: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_49: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_50: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_59: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_60: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_63: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_64: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: u8 = 0u8;
let mut t_67: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_68: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_69: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut r_82: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_83: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_84: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_85: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_86: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut r_87: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut v_88: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_89: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut x_90: Tstd_Tuple2_e4792496 = Tstd_Tuple2_e4792496::__nm_zero();
let mut t_91: Tstd_Option_cd91190e = Tstd_Option_cd91190e::__nm_zero();
let mut t_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut r_96: Arc<str> = Arc::<str>::from("");
let mut v_97: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut r_98: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut r_104: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
t_0 = a2.f_0.clone();
t_1 = k_strata_kernel_query_plan_orderable_1ea09936_u(a0.clone(), t_0);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_2 = __f0.clone();
t_3 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
t_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_5 = Tstd_Tuple2_e4792496 { f_0: t_3, f_1: t_4 };
t_6 = t_5;
t_8 = 0u64;
t_9 = (a1.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = a1[__nm_ix(t_8)].clone();
t_11 = t_6.f_0.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_12 = t_7.f_0.clone();
t_13 = a2.f_0.clone();
t_14 = __nm_seq(&*(t_12), &*(t_13));
if (t_14) != 0 {
r_45 = t_6;
} else {
t_15 = t_7.f_1.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_16 = __f0.clone();
t_17 = t_7.f_0.clone();
t_18 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_19 = __f0.clone();
t_20 = v_19.f_0.clone();
t_21 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_16)) };
t_22 = a2.f_0.clone();
t_23 = a2.f_1.clone();
t_24 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(t_22, t_23)) };
t_25 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_20, f_1: t_21, f_2: t_24 };
t_26 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_25)) };
t_27 = t_6.f_1.clone();
r_40 = Tstd_Tuple2_e4792496 { f_0: t_26, f_1: t_27 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_28 = __f0.clone();
t_29 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
t_30 = t_6.f_1.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_31 = t_7.f_0.clone();
t_32 = a2.f_0.clone();
t_33 = __nm_cat(&*(Arc::<str>::from(") cannot serve it: ")), &*(v_28));
t_34 = __nm_cat(&*(t_32), &*(t_33));
t_35 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_34));
t_36 = __nm_cat(&*(t_31), &*(t_35));
t_37 = __nm_cat(&*(Arc::<str>::from("the pair index (")), &*(t_36));
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_37)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_38 = __f0.clone();
r_39 = t_6.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_40 = Tstd_Tuple2_e4792496 { f_0: t_29, f_1: r_39 };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_40;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_41 = __f0.clone();
r_44 = t_6;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_44 = t_6;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
}
r_47 = r_45;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_46 = __f0.clone();
r_47 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_47;
t_8 = (t_8).wrapping_add(1u64);
}
x_48 = t_6;
t_49 = x_48;
t_51 = 0u64;
t_52 = (a1.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.query_plan.pair_plan");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = a1[__nm_ix(t_51)].clone();
t_54 = t_49.f_0.clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_55 = t_50.f_0.clone();
t_56 = a2.f_0.clone();
t_57 = __nm_seq(&*(t_55), &*(t_56));
if (t_57) != 0 {
r_87 = t_49;
} else {
t_58 = t_50.f_1.clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_59 = __f0.clone();
r_86 = t_49;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_60 = __f0.clone();
t_61 = t_50.f_0.clone();
t_62 = k_strata_kernel_query_plan_indexable_e8945287_u(a0.clone(), t_61);
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_63 = __f0.clone();
t_64 = v_63.f_0.clone();
t_65 = a2.f_0.clone();
t_66 = a2.f_1.clone();
t_67 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C2(t_65, t_66)) };
t_68 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_64, f_1: v_60, f_2: t_67 };
t_69 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C1(t_68)) };
t_70 = t_49.f_1.clone();
r_83 = Tstd_Tuple2_e4792496 { f_0: t_69, f_1: t_70 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_71 = __f0.clone();
t_72 = Tstd_Option_cd91190e { v: Arc::new(__nm_Tstd_Option_cd91190e::C0) };
t_73 = t_49.f_1.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_74 = t_50.f_0.clone();
t_75 = a2.f_0.clone();
t_76 = __nm_cat(&*(Arc::<str>::from(") cannot serve it: ")), &*(v_71));
t_77 = __nm_cat(&*(t_75), &*(t_76));
t_78 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_77));
t_79 = __nm_cat(&*(t_74), &*(t_78));
t_80 = __nm_cat(&*(Arc::<str>::from("the pair index (")), &*(t_79));
r_82 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_80)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_81 = __f0.clone();
r_82 = t_49.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_83 = Tstd_Tuple2_e4792496 { f_0: t_72, f_1: r_82 };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_83;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
r_86 = t_49;
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
}
r_89 = r_87;
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_88 = __f0.clone();
r_89 = t_49;
}
_ => {
__nm_trap();
}
}
}
t_49 = r_89;
t_51 = (t_51).wrapping_add(1u64);
}
x_90 = t_49;
t_91 = x_90.f_0.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_cd91190e::C0 => {
t_92 = x_90.f_1.clone();
{ let __nm_s = t_92;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_93 = a2.f_0.clone();
t_94 = __nm_cat(&*(t_93), &*(Arc::<str>::from(") would serve.")));
r_96 = __nm_cat(&*(Arc::<str>::from("its filter has no condition `field == value` or `field in list` at its top level on another field, which a pair index (field, ")), &*(t_94));
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_95 = __f0.clone();
r_96 = v_95;
}
_ => {
__nm_trap();
}
}
}
r_98 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(r_96)) };
}
__nm_Tstd_Option_cd91190e::C1(__f0) => {
v_97 = __f0.clone();
r_98 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C0(v_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_99 = __f0.clone();
t_100 = a2.f_0.clone();
t_101 = __nm_cat(&*(Arc::<str>::from(") serves it: ")), &*(v_99));
t_102 = __nm_cat(&*(t_100), &*(t_101));
t_103 = __nm_cat(&*(Arc::<str>::from("no pair index (field, ")), &*(t_102));
r_104 = Tstrata_types_Result_e4ffcd7d { v: Arc::new(__nm_Tstrata_types_Result_e4ffcd7d::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
return r_104;
}

pub fn k_strata_kernel_query_plan_plan_hint_8300d443_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_3: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_14: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut x_40: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_49: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut v_51: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut v_53: Arc<str> = Arc::<str>::from("");
let mut r_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut r_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_59: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_60: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_65: u8 = 0u8;
let mut t_66: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_67: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_69: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut v_71: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut v_73: Arc<str> = Arc::<str>::from("");
let mut r_74: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_75: Arc<str> = Arc::<str>::from("");
let mut t_76: u8 = 0u8;
let mut r_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut r_85: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut r_88: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_89: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_90: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_94: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_95: Arc<Vec<Tstd_Tuple2_0a298ea2>> = Arc::new(Vec::new());
let mut t_96: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_98: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_99: u64 = 0u64;
let mut t_100: u64 = 0u64;
let mut t_102: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_103: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_106: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_108: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_109: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_111: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_112: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_113: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_114: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_115: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_116: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_117: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_118: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut v_120: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut v_122: Arc<str> = Arc::<str>::from("");
let mut r_123: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_124: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut r_132: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_133: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_134: Arc<str> = Arc::<str>::from("");
let mut r_135: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_136: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_137: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_138: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_139: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_140: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_144: u64 = 0u64;
let mut t_145: u64 = 0u64;
let mut t_147: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_148: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_149: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_150: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_151: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_152: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_153: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_154: u64 = 0u64;
let mut t_155: u64 = 0u64;
let mut t_157: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_158: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut v_160: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut v_162: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_163: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_164: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_165: Arc<str> = Arc::<str>::from("");
let mut r_166: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_169: Big = Big::default();
let mut t_170: Big = Big::default();
let mut t_171: u8 = 0u8;
let mut t_172: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_173: Big = Big::default();
let mut t_174: Big = Big::default();
let mut t_175: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_176: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_177: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_182: Big = Big::default();
let mut t_183: Big = Big::default();
let mut t_184: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut r_188: Arc<str> = Arc::<str>::from("");
let mut r_189: Arc<str> = Arc::<str>::from("");
let mut r_190: Arc<str> = Arc::<str>::from("");
let mut v_191: Arc<str> = Arc::<str>::from("");
let mut r_192: Arc<str> = Arc::<str>::from("");
let mut r_193: Arc<str> = Arc::<str>::from("");
let mut v_194: Arc<str> = Arc::<str>::from("");
let mut r_195: Arc<str> = Arc::<str>::from("");
let mut v_196: Arc<str> = Arc::<str>::from("");
let mut r_197: Arc<str> = Arc::<str>::from("");
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = a1.f_1.clone();
x_3 = k_std_map_get_72d7be2b_u(t_0, t_1, t_2);
t_4 = Big::S(1i64);
t_5 = a1.f_4.clone();
t_6 = __nm_bofu((((t_5.len() as u64)) as u128));
t_7 = __nm_blt(t_4, t_6);
if (t_7) != 0 {
t_8 = a1.f_4.clone();
t_9 = Big::S(0i64);
t_10 = Big::S(1i64);
t_11 = __nm_bofu((((t_8.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(t_11.clone(), t_9.clone())) | (__nm_blt(__nm_bsub(t_11.clone(), t_9.clone()), t_10.clone())))))))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_12 = __nm_arr_slice("strata.kernel.query_plan.plan_hint", t_8, ((__nm_btos(t_9)) as u64), ((__nm_btos(t_10)) as u64));
t_13 = Tstrata_types_QueryDef { f_4: t_12, ..a1.clone() };
x_14 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_13);
{ let __nm_s = x_14.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
t_15 = k_strata_kernel_query_plan_describe_e06a09b4(x_14);
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_15)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_query_plan_describe_e06a09b4(x_14);
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_17)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_18 = __f0.clone();
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_19;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0.clone();
t_21 = a1.f_4.clone();
t_22 = Big::S(0i64);
t_23 = __nm_bofu((((t_21.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_ble(t_23, t_22.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_24 = t_21[__nm_ix(((__nm_btos(t_22)) as u64))].clone();
t_25 = t_24.f_0.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("ordering by ")), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" alone would let ")));
t_28 = __nm_cat(&*(t_27), &*(v_20));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" serve it")));
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_29)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_30;
} else {
r_31 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
x_32 = r_31;
{ let __nm_s = x_32;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_33 = a1.f_4.clone();
t_34 = __nm_bofu((((t_33.len() as u64)) as u128));
t_35 = Big::S(1i64);
t_36 = __nm_beq(t_34, t_35);
if (t_36) != 0 {
t_37 = a1.f_4.clone();
t_38 = Big::S(0i64);
t_39 = __nm_bofu((((t_37.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_38.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_40 = t_37[__nm_ix(((__nm_btos(t_38)) as u64))].clone();
t_41 = x_40.f_0.clone();
t_42 = __nm_seq(&*(t_41), &*(Arc::<str>::from("$id")));
t_43 = x_40.f_1.clone();
t_44 = ((t_42) & (t_43));
if (t_44) != 0 {
t_45 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_46 = Tstrata_types_OrderKey { f_0: Arc::<str>::from("$id"), f_1: 0u8 };
t_47 = { let mut __t = t_45; let __v = t_46; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
t_48 = Tstrata_types_QueryDef { f_4: t_47, ..a1.clone() };
x_49 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_48);
{ let __nm_s = x_49.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
t_50 = k_strata_kernel_query_plan_describe_e06a09b4(x_49);
r_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_50)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_query_plan_describe_e06a09b4(x_49);
r_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_52)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_53 = __f0.clone();
r_54 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_54;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0.clone();
t_56 = __nm_cat(&*(Arc::<str>::from("ordering by the record id ascending would let ")), &*(v_55));
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(" serve it")));
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_57)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
} else {
r_59 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
x_60 = r_59;
{ let __nm_s = x_60;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_61 = x_40.f_0.clone();
t_62 = __nm_seq(&*(t_61), &*(Arc::<str>::from("$created_at")));
t_63 = ((t_62) ^ (1u8));
if (t_63) != 0 {
t_64 = Arc::new(Vec::<Tstrata_types_OrderKey>::new());
t_65 = x_40.f_1.clone();
t_66 = Tstrata_types_OrderKey { f_0: Arc::<str>::from("$created_at"), f_1: t_65 };
t_67 = { let mut __t = t_64; let __v = t_66; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
t_68 = Tstrata_types_QueryDef { f_4: t_67, ..a1.clone() };
x_69 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), t_68);
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
t_70 = k_strata_kernel_query_plan_describe_e06a09b4(x_69);
r_74 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_70)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_query_plan_describe_e06a09b4(x_69);
r_74 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_72)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_73 = __f0.clone();
r_74 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_74;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_85 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_75 = __f0.clone();
t_76 = x_40.f_1.clone();
if (t_76) != 0 {
r_77 = Arc::<str>::from(" descending");
} else {
r_77 = Arc::<str>::from("");
}
t_78 = __nm_cat(&*(Arc::<str>::from("ordering by $created_at")), &*(r_77));
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(" instead of ")));
t_80 = x_40.f_0.clone();
t_81 = __nm_cat(&*(t_79), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(" would let ")));
t_83 = __nm_cat(&*(t_82), &*(v_75));
t_84 = __nm_cat(&*(t_83), &*(Arc::<str>::from(" serve it")));
r_85 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_85;
} else {
r_86 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_88 = r_86;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_87 = __f0.clone();
r_88 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
} else {
r_89 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
x_90 = r_89;
{ let __nm_s = x_90;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_91 = a1.f_1.clone();
t_92 = t_91.f_0.clone();
r_193 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" is not an object type")));
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_93 = __f0.clone();
t_94 = v_93.f_2.clone();
t_95 = k_std_map_entries_c5154c12(t_94);
t_96 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_97 = t_96;
t_99 = 0u64;
t_100 = (t_95.len() as u64);
'l_L_101: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = t_95[__nm_ix(t_99)].clone();
{ let __nm_s = t_97.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_102 = t_98.f_1.clone();
t_103 = t_102.f_6.clone();
{ let __nm_s = t_103;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_133 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_104 = __f0.clone();
t_105 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_106 = a0.f_1.clone();
t_107 = a1.f_1.clone();
t_108 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_109 = v_93.f_2.clone();
t_110 = t_98.f_0.clone();
t_111 = t_98.f_1.clone();
t_112 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_113 = Tstrata_types_FieldDef { f_6: t_112, ..t_111 };
t_114 = k_std_map_insert_26864234_u(t_108, t_109, t_110, t_113);
t_115 = Tstrata_types_ObjectTypeDef { f_2: t_114, ..v_93.clone() };
t_116 = k_std_map_insert_45005843_u(t_105, t_106, t_107, t_115);
x_117 = Tstrata_types_TenantSchema { f_1: t_116, ..a0.clone() };
x_118 = k_strata_kernel_query_plan_plan_query_4ad84954_u(x_117, a1.clone());
{ let __nm_s = x_118.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
t_119 = k_strata_kernel_query_plan_describe_e06a09b4(x_118);
r_123 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_119)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_120 = __f0.clone();
t_121 = k_strata_kernel_query_plan_describe_e06a09b4(x_118);
r_123 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_121)) };
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_122 = __f0.clone();
r_123 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
x_124 = r_123;
{ let __nm_s = x_124;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_132 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_125 = __f0.clone();
t_126 = t_98.f_0.clone();
t_127 = t_126.f_0.clone();
t_128 = __nm_cat(&*(Arc::<str>::from("removing the read condition of ")), &*(t_127));
t_129 = __nm_cat(&*(t_128), &*(Arc::<str>::from(" would let ")));
t_130 = __nm_cat(&*(t_129), &*(v_125));
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" serve it (a field with a read condition is never indexed, so that neither the order nor the page boundaries show it)")));
r_132 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_131)) };
}
_ => {
__nm_trap();
}
}
}
r_133 = r_132;
}
_ => {
__nm_trap();
}
}
}
r_135 = r_133;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_134 = __f0.clone();
r_135 = t_97;
}
_ => {
__nm_trap();
}
}
}
t_97 = r_135;
t_99 = (t_99).wrapping_add(1u64);
}
x_136 = t_97;
{ let __nm_s = x_136;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_137 = a1.f_2.clone();
{ let __nm_s = t_137;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_140 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_138 = __f0.clone();
t_139 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_140 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_138, t_139);
}
_ => {
__nm_trap();
}
}
}
t_141 = Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
t_142 = t_141;
t_144 = 0u64;
t_145 = (r_140.len() as u64);
'l_L_146: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = r_140[__nm_ix(t_144)].clone();
t_147 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_143, a1.clone());
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstd_Option_51a4190c::C0 => {
r_149 = t_142;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
v_148 = __f0.clone();
r_149 = { let mut __t = t_142; let __v = v_148; __nm_push("strata.kernel.query_plan.plan_hint", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_142 = r_149;
t_144 = (t_144).wrapping_add(1u64);
}
x_150 = t_142;
t_151 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_152 = t_151;
t_154 = 0u64;
t_155 = (x_150.len() as u64);
'l_L_156: loop {
__nm_tick("strata.kernel.query_plan.plan_hint");
if ((((t_154) >= (t_155)) as u8)) != 0 {
break 'l_L_156;
} else {
}
t_153 = x_150[__nm_ix(t_154)].clone();
{ let __nm_s = t_152.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_157 = t_153.f_1.clone();
{ let __nm_s = t_157;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_158 = __f0.clone();
t_159 = t_153.f_0.clone();
r_164 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_159)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_160 = __f0.clone();
t_161 = t_153.f_0.clone();
r_164 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_161)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_162 = __f0.clone();
v_163 = __f1.clone();
r_164 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
r_166 = r_164;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_165 = __f0.clone();
r_166 = t_152;
}
_ => {
__nm_trap();
}
}
}
t_152 = r_166;
t_154 = (t_154).wrapping_add(1u64);
}
{ let __nm_s = t_152;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_190 = Arc::<str>::from("no single change was found; an index serves a top-level condition `field == value` or `field in list` on a field without a read condition, ordered by nothing, by the record id, by that field, or by an integer or time field, $created_at or $updated_at");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_167 = __f0.clone();
t_168 = a1.f_4.clone();
t_169 = __nm_bofu((((t_168.len() as u64)) as u128));
t_170 = Big::S(1i64);
t_171 = __nm_beq(t_169, t_170);
if (t_171) != 0 {
t_172 = a1.f_4.clone();
t_173 = Big::S(0i64);
t_174 = __nm_bofu((((t_172.len() as u64)) as u128));
if (((__nm_blt(t_173.clone(), Big::S(0i64))) | (__nm_ble(t_174, t_173.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_175 = t_172[__nm_ix(((__nm_btos(t_173)) as u64))].clone();
t_176 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_93, x_150, t_175);
{ let __nm_s = t_176;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
v_177 = __f0.clone();
r_188 = Arc::<str>::from("no single change was found");
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
v_178 = __f0.clone();
t_179 = __nm_cat(&*(Arc::<str>::from("no single change was found; the pair index (")), &*(v_167));
t_180 = __nm_cat(&*(t_179), &*(Arc::<str>::from(", ")));
t_181 = a1.f_4.clone();
t_182 = Big::S(0i64);
t_183 = __nm_bofu((((t_181.len() as u64)) as u128));
if (((__nm_blt(t_182.clone(), Big::S(0i64))) | (__nm_ble(t_183, t_182.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_hint", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_184 = t_181[__nm_ix(((__nm_btos(t_182)) as u64))].clone();
t_185 = t_184.f_0.clone();
t_186 = __nm_cat(&*(t_180), &*(t_185));
t_187 = __nm_cat(&*(t_186), &*(Arc::<str>::from(") is the one its filter and order point at, and ")));
r_188 = __nm_cat(&*(t_187), &*(v_178));
}
_ => {
__nm_trap();
}
}
}
r_189 = r_188;
} else {
r_189 = Arc::<str>::from("no single change was found; an index serves a top-level condition `field == value` or `field in list` on a field without a read condition, ordered by nothing, by the record id, by that field, or by an integer or time field, $created_at or $updated_at");
}
r_190 = r_189;
}
_ => {
__nm_trap();
}
}
}
r_192 = r_190;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_191 = __f0.clone();
r_192 = v_191;
}
_ => {
__nm_trap();
}
}
}
r_193 = r_192;
}
_ => {
__nm_trap();
}
}
}
r_195 = r_193;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_194 = __f0.clone();
r_195 = v_194;
}
_ => {
__nm_trap();
}
}
}
r_197 = r_195;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_196 = __f0.clone();
r_197 = v_196;
}
_ => {
__nm_trap();
}
}
}
return r_197;
}

pub fn k_strata_kernel_query_plan_plan_query_4ad84954_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryDef) -> Tstrata_kernel_query_plan_QueryPlan {
let mut t_0: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut r_15: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut r_16: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut x_17: Tstd_Option_b0897ed0 = Tstd_Option_b0897ed0::__nm_zero();
let mut t_18: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_19: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_28: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut x_34: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Tstd_Option_51a4190c = Tstd_Option_51a4190c::__nm_zero();
let mut v_42: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut r_43: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut x_44: Arc<Vec<Tstd_Tuple2_059acdc9>> = Arc::new(Vec::new());
let mut t_45: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_47: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_48: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_49: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_53: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_54: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_55: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_58: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_60: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_61: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_62: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_63: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_64: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_65: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut r_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_71: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_72: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_73: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_74: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_75: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_76: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_77: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut x_78: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_79: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_80: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut t_84: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut v_85: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_86: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_87: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_90: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_91: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_92: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_93: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_94: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut t_95: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_96: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_99: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_100: Arc<str> = Arc::<str>::from("");
let mut r_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_102: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_103: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_104: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut v_105: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_106: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_107: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut x_108: Tstd_Tuple2_1aab4c24 = Tstd_Tuple2_1aab4c24::__nm_zero();
let mut t_109: Tstd_Option_4d2b4fbd = Tstd_Option_4d2b4fbd::__nm_zero();
let mut t_110: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut r_112: Arc<str> = Arc::<str>::from("");
let mut v_113: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_114: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_115: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: u8 = 0u8;
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_types_Result_567d44e7 = Tstrata_types_Result_567d44e7::__nm_zero();
let mut v_120: Tstd_Tuple2_0a298ea2 = Tstd_Tuple2_0a298ea2::__nm_zero();
let mut t_121: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_122: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_123: Tstd_Tuple2_059acdc9 = Tstd_Tuple2_059acdc9::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: u8 = 0u8;
let mut t_130: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut r_131: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut x_132: Arc<Vec<Tstrata_kernel_query_plan_Atom>> = Arc::new(Vec::new());
let mut t_133: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_134: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_135: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_136: u64 = 0u64;
let mut t_137: u64 = 0u64;
let mut v_139: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_140: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_141: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_142: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_143: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut v_144: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_145: Tstd_Option_e957be88 = Tstd_Option_e957be88::__nm_zero();
let mut t_146: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_147: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_148: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_149: u64 = 0u64;
let mut t_150: u64 = 0u64;
let mut v_152: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_153: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_154: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_155: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut r_156: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut v_157: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut r_158: Tstd_Option_d8ae6517 = Tstd_Option_d8ae6517::__nm_zero();
let mut t_159: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_161: Tstrata_kernel_query_plan_Atom = Tstrata_kernel_query_plan_Atom::__nm_zero();
let mut t_162: u64 = 0u64;
let mut t_163: u64 = 0u64;
let mut v_165: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut v_166: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut v_167: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_168: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_169: Tstd_Tuple2_3e60253a = Tstd_Tuple2_3e60253a::__nm_zero();
let mut r_170: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut x_171: Arc<Vec<Tstd_Tuple2_3e60253a>> = Arc::new(Vec::new());
let mut t_172: Big = Big::default();
let mut t_173: Big = Big::default();
let mut t_174: u8 = 0u8;
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_182: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_183: u8 = 0u8;
let mut t_184: u8 = 0u8;
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_189: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_190: u8 = 0u8;
let mut t_191: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_192: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_193: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_194: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut r_195: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_196: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_197: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_198: u8 = 0u8;
let mut t_199: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_200: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_201: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_202: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_203: Tstrata_kernel_query_plan_Operand = Tstrata_kernel_query_plan_Operand::__nm_zero();
let mut t_204: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_205: Tstrata_kernel_query_plan_Probe = Tstrata_kernel_query_plan_Probe::__nm_zero();
let mut t_206: u8 = 0u8;
let mut t_207: Tstrata_kernel_query_plan_PlanOrder = Tstrata_kernel_query_plan_PlanOrder::__nm_zero();
let mut t_208: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut t_209: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_210: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut r_216: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut x_217: Tstrata_types_Result_e38d6b4c = Tstrata_types_Result_e38d6b4c::__nm_zero();
let mut v_218: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Tstrata_types_Result_e4ffcd7d = Tstrata_types_Result_e4ffcd7d::__nm_zero();
let mut v_221: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut r_225: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_226: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_227: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_228: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_229: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_230: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_231: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
t_0 = a1.f_4.clone();
x_1 = __nm_bofu((((t_0.len() as u64)) as u128));
t_2 = Big::S(1i64);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
r_231 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::<str>::from("it orders by more than one key, and an index serves an order by one field or by the record id"))) };
} else {
t_4 = Big::S(0i64);
t_5 = __nm_beq(x_1, t_4);
if (t_5) != 0 {
r_16 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C0) };
} else {
t_6 = a1.f_4.clone();
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((t_6.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.query_plan.plan_query", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_9 = t_6[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
t_10 = x_9.f_0.clone();
t_11 = __nm_seq(&*(t_10), &*(Arc::<str>::from("$id")));
t_12 = x_9.f_1.clone();
t_13 = ((t_12) ^ (1u8));
t_14 = ((t_11) & (t_13));
if (t_14) != 0 {
r_15 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C0) };
} else {
r_15 = Tstd_Option_b0897ed0 { v: Arc::new(__nm_Tstd_Option_b0897ed0::C1(x_9)) };
}
r_16 = r_15;
}
x_17 = r_16;
t_18 = a1.f_2.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
{ let __nm_s = x_17;
match &*__nm_s.v {
__nm_Tstd_Option_b0897ed0::C0 => {
r_23 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C0) };
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
v_19 = __f0.clone();
t_20 = v_19.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("it has no filter and orders by ")), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(": a record without a value of the field takes part in the order, and the index holds no entry for a missing value")));
r_23 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_22)) };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_23;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = a0.f_1.clone();
t_27 = a1.f_1.clone();
x_28 = k_std_map_get_72d7be2b_u(t_25, t_26, t_27);
{ let __nm_s = x_28;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_29 = a1.f_1.clone();
t_30 = t_29.f_0.clone();
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(" is not an object type")));
r_229 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_31)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_32 = __f0.clone();
t_33 = Arc::new(Vec::<Tstrata_types_Expr>::new());
x_34 = k_strata_kernel_query_plan_conjuncts_99d2e686_u(v_24, t_33);
t_35 = Arc::new(Vec::<Tstd_Tuple2_059acdc9>::new());
t_36 = t_35;
t_38 = 0u64;
t_39 = (x_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = x_34[__nm_ix(t_38)].clone();
t_41 = k_strata_kernel_query_plan_atom_of_85006c19_u(t_37, a1.clone());
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_51a4190c::C0 => {
r_43 = t_36;
}
__nm_Tstd_Option_51a4190c::C1(__f0) => {
v_42 = __f0.clone();
r_43 = { let mut __t = t_36; let __v = v_42; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_36 = r_43;
t_38 = (t_38).wrapping_add(1u64);
}
x_44 = t_36;
{ let __nm_s = x_17;
match &*__nm_s.v {
__nm_Tstd_Option_b0897ed0::C0 => {
t_45 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
t_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_47 = Tstd_Tuple2_1aab4c24 { f_0: t_45, f_1: t_46 };
t_48 = t_47;
t_50 = 0u64;
t_51 = (x_44.len() as u64);
'l_L_52: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
t_49 = x_44[__nm_ix(t_50)].clone();
t_53 = t_49.f_1.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_54 = __f0.clone();
t_55 = t_48.f_0.clone();
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_56 = t_49.f_0.clone();
t_57 = k_strata_kernel_query_plan_indexable_e8945287_u(v_32.clone(), t_56);
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_58 = __f0.clone();
t_59 = v_58.f_0.clone();
t_60 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_54)) };
t_61 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
t_62 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_59, f_1: t_60, f_2: t_61 };
t_63 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_62)) };
t_64 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_63)) };
t_65 = t_48.f_1.clone();
r_71 = Tstd_Tuple2_1aab4c24 { f_0: t_64, f_1: t_65 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_66 = __f0.clone();
t_67 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
t_68 = t_48.f_1.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_70 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_66)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_69 = __f0.clone();
r_70 = t_48.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_71 = Tstd_Tuple2_1aab4c24 { f_0: t_67, f_1: r_70 };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_72 = __f0.clone();
r_73 = t_48;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_73;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_74 = __f0.clone();
r_77 = t_48;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_77 = t_48;
}
_ => {
__nm_trap();
}
}
}
t_48 = r_77;
t_50 = (t_50).wrapping_add(1u64);
}
x_78 = t_48;
t_79 = x_78;
t_81 = 0u64;
t_82 = (x_44.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = x_44[__nm_ix(t_81)].clone();
t_84 = t_80.f_1.clone();
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_85 = __f0.clone();
r_107 = t_79;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_86 = __f0.clone();
t_87 = t_79.f_0.clone();
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_88 = t_80.f_0.clone();
t_89 = k_strata_kernel_query_plan_indexable_e8945287_u(v_32.clone(), t_88);
{ let __nm_s = t_89;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_90 = __f0.clone();
t_91 = v_90.f_0.clone();
t_92 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C0) };
t_93 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_91, f_1: v_86, f_2: t_92 };
t_94 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_93)) };
t_95 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C1(t_94)) };
t_96 = t_79.f_1.clone();
r_102 = Tstd_Tuple2_1aab4c24 { f_0: t_95, f_1: t_96 };
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_97 = __f0.clone();
t_98 = Tstd_Option_4d2b4fbd { v: Arc::new(__nm_Tstd_Option_4d2b4fbd::C0) };
t_99 = t_79.f_1.clone();
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_97)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_100 = __f0.clone();
r_101 = t_79.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_102 = Tstd_Tuple2_1aab4c24 { f_0: t_98, f_1: r_101 };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_102;
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_103 = __f0.clone();
r_104 = t_79;
}
_ => {
__nm_trap();
}
}
}
r_107 = r_104;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
r_107 = t_79;
}
_ => {
__nm_trap();
}
}
}
t_79 = r_107;
t_81 = (t_81).wrapping_add(1u64);
}
x_108 = t_79;
t_109 = x_108.f_0.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_4d2b4fbd::C0 => {
t_110 = x_108.f_1.clone();
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_112 = Arc::<str>::from("its filter has no condition `field == value` or `field in list` at its top level, which is what an index serves in record id order");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_111 = __f0.clone();
r_112 = v_111;
}
_ => {
__nm_trap();
}
}
}
r_114 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(r_112)) };
}
__nm_Tstd_Option_4d2b4fbd::C1(__f0) => {
v_113 = __f0.clone();
r_114 = v_113;
}
_ => {
__nm_trap();
}
}
}
r_228 = r_114;
}
__nm_Tstd_Option_b0897ed0::C1(__f0) => {
v_115 = __f0.clone();
t_116 = v_115.f_0.clone();
t_117 = __nm_seq(&*(t_116), &*(Arc::<str>::from("$id")));
if (t_117) != 0 {
r_227 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(Arc::<str>::from("it orders by the record id descending, and an index serves the id ascending"))) };
} else {
t_118 = v_115.f_0.clone();
t_119 = k_strata_kernel_query_plan_indexable_e8945287_u(v_32.clone(), t_118);
{ let __nm_s = t_119;
match &*__nm_s.v {
__nm_Tstrata_types_Result_567d44e7::C0(__f0) => {
v_120 = __f0.clone();
t_121 = Arc::new(Vec::<Tstrata_kernel_query_plan_Atom>::new());
t_122 = t_121;
t_124 = 0u64;
t_125 = (x_44.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = x_44[__nm_ix(t_124)].clone();
t_127 = t_123.f_0.clone();
t_128 = v_115.f_0.clone();
t_129 = __nm_seq(&*(t_127), &*(t_128));
if (t_129) != 0 {
t_130 = t_123.f_1.clone();
r_131 = { let mut __t = t_122; let __v = t_130; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
} else {
r_131 = t_122;
}
t_122 = r_131;
t_124 = (t_124).wrapping_add(1u64);
}
x_132 = t_122;
t_133 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
t_134 = t_133;
t_136 = 0u64;
t_137 = (x_132.len() as u64);
'l_L_138: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = x_132[__nm_ix(t_136)].clone();
{ let __nm_s = t_134.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_139 = __f0.clone();
r_143 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C1(v_139)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_140 = __f0.clone();
r_143 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
r_143 = Tstd_Option_e957be88 { v: Arc::new(__nm_Tstd_Option_e957be88::C0) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_143;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_144 = __f0.clone();
r_145 = t_134;
}
_ => {
__nm_trap();
}
}
}
t_134 = r_145;
t_136 = (t_136).wrapping_add(1u64);
}
{ let __nm_s = t_134;
match &*__nm_s.v {
__nm_Tstd_Option_e957be88::C0 => {
t_146 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) };
t_147 = t_146;
t_149 = 0u64;
t_150 = (x_132.len() as u64);
'l_L_151: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_149) >= (t_150)) as u8)) != 0 {
break 'l_L_151;
} else {
}
t_148 = x_132[__nm_ix(t_149)].clone();
{ let __nm_s = t_147.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d8ae6517::C0 => {
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_152 = __f0.clone();
r_156 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) };
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_153 = __f0.clone();
r_156 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C1(v_153)) };
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_154 = __f0.clone();
v_155 = __f1.clone();
r_156 = Tstd_Option_d8ae6517 { v: Arc::new(__nm_Tstd_Option_d8ae6517::C0) };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_156;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
v_157 = __f0.clone();
r_158 = t_147;
}
_ => {
__nm_trap();
}
}
}
t_147 = r_158;
t_149 = (t_149).wrapping_add(1u64);
}
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstd_Option_d8ae6517::C0 => {
t_159 = Arc::new(Vec::<Tstd_Tuple2_3e60253a>::new());
t_160 = t_159;
t_162 = 0u64;
t_163 = (x_132.len() as u64);
'l_L_164: loop {
__nm_tick("strata.kernel.query_plan.plan_query");
if ((((t_162) >= (t_163)) as u8)) != 0 {
break 'l_L_164;
} else {
}
t_161 = x_132[__nm_ix(t_162)].clone();
{ let __nm_s = t_161;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_Atom::C0(__f0) => {
v_165 = __f0.clone();
r_170 = t_160;
}
__nm_Tstrata_kernel_query_plan_Atom::C1(__f0) => {
v_166 = __f0.clone();
r_170 = t_160;
}
__nm_Tstrata_kernel_query_plan_Atom::C2(__f0, __f1) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
t_169 = Tstd_Tuple2_3e60253a { f_0: v_167, f_1: v_168 };
r_170 = { let mut __t = t_160; let __v = t_169; __nm_push("strata.kernel.query_plan.plan_query", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_160 = r_170;
t_162 = (t_162).wrapping_add(1u64);
}
x_171 = t_160;
t_172 = __nm_bofu((((x_171.len() as u64)) as u128));
t_173 = Big::S(0i64);
t_174 = __nm_beq(t_172, t_173);
if (t_174) != 0 {
t_175 = v_115.f_0.clone();
t_176 = __nm_cat(&*(Arc::<str>::from("it orders by ")), &*(t_175));
t_177 = __nm_cat(&*(t_176), &*(Arc::<str>::from(", but its filter has no condition on ")));
t_178 = v_115.f_0.clone();
t_179 = __nm_cat(&*(t_177), &*(t_178));
t_180 = __nm_cat(&*(t_179), &*(Arc::<str>::from(" at its top level, and an index serves the field it orders by")));
r_195 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_180)) };
} else {
t_181 = v_120.f_1.clone();
t_182 = t_181.f_2.clone();
t_183 = k_strata_kernel_query_plan_rangeable_fa804c60(t_182);
t_184 = ((t_183) ^ (1u8));
if (t_184) != 0 {
t_185 = v_115.f_0.clone();
t_186 = __nm_cat(&*(Arc::<str>::from("it compares ")), &*(t_185));
t_187 = __nm_cat(&*(t_186), &*(Arc::<str>::from(" with <, <=, > or >=, and the index orders only integer and time fields (text longer than 240 bytes has no index key, and references and truth values have no order)")));
r_194 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_187)) };
} else {
t_188 = v_120.f_0.clone();
t_189 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C3(x_171)) };
t_190 = v_115.f_1.clone();
t_191 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(t_190)) };
t_192 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_188, f_1: t_189, f_2: t_191 };
t_193 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_192)) };
r_194 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_193)) };
}
r_195 = r_194;
}
r_202 = r_195;
}
__nm_Tstd_Option_d8ae6517::C1(__f0) => {
v_196 = __f0.clone();
t_197 = v_120.f_0.clone();
t_198 = v_115.f_1.clone();
t_199 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(t_198)) };
t_200 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_197, f_1: v_196, f_2: t_199 };
t_201 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_200)) };
r_202 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_201)) };
}
_ => {
__nm_trap();
}
}
}
r_210 = r_202;
}
__nm_Tstd_Option_e957be88::C1(__f0) => {
v_203 = __f0.clone();
t_204 = v_120.f_0.clone();
t_205 = Tstrata_kernel_query_plan_Probe { v: Arc::new(__nm_Tstrata_kernel_query_plan_Probe::C0(v_203)) };
t_206 = v_115.f_1.clone();
t_207 = Tstrata_kernel_query_plan_PlanOrder { v: Arc::new(__nm_Tstrata_kernel_query_plan_PlanOrder::C1(t_206)) };
t_208 = Tstrata_kernel_query_plan_IndexPlan { f_0: t_204, f_1: t_205, f_2: t_207 };
t_209 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(t_208)) };
r_210 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C0(t_209)) };
}
_ => {
__nm_trap();
}
}
}
r_216 = r_210;
}
__nm_Tstrata_types_Result_567d44e7::C1(__f0) => {
v_211 = __f0.clone();
t_212 = v_115.f_0.clone();
t_213 = __nm_cat(&*(Arc::<str>::from("it orders by ")), &*(t_212));
t_214 = __nm_cat(&*(t_213), &*(Arc::<str>::from(": ")));
t_215 = __nm_cat(&*(t_214), &*(v_211));
r_216 = Tstrata_types_Result_e38d6b4c { v: Arc::new(__nm_Tstrata_types_Result_e38d6b4c::C1(t_215)) };
}
_ => {
__nm_trap();
}
}
}
x_217 = r_216;
{ let __nm_s = x_217;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e38d6b4c::C0(__f0) => {
v_218 = __f0.clone();
r_226 = v_218;
}
__nm_Tstrata_types_Result_e38d6b4c::C1(__f0) => {
v_219 = __f0.clone();
t_220 = k_strata_kernel_query_plan_pair_plan_12e77709_u(v_32, x_44, v_115);
{ let __nm_s = t_220;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e4ffcd7d::C0(__f0) => {
v_221 = __f0.clone();
r_225 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C1(v_221)) };
}
__nm_Tstrata_types_Result_e4ffcd7d::C1(__f0) => {
v_222 = __f0.clone();
t_223 = __nm_cat(&*(v_219), &*(Arc::<str>::from("; and ")));
t_224 = __nm_cat(&*(t_223), &*(v_222));
r_225 = Tstrata_kernel_query_plan_QueryPlan { v: Arc::new(__nm_Tstrata_kernel_query_plan_QueryPlan::C2(t_224)) };
}
_ => {
__nm_trap();
}
}
}
r_226 = r_225;
}
_ => {
__nm_trap();
}
}
}
r_227 = r_226;
}
r_228 = r_227;
}
_ => {
__nm_trap();
}
}
}
r_229 = r_228;
}
_ => {
__nm_trap();
}
}
}
r_230 = r_229;
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
}
return r_231;
}

pub fn k_strata_kernel_query_plan_rangeable_fa804c60(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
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
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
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
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: i64 = 0i64;
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_3 = __f0.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_4 = __f0.clone();
r_6 = 1u8;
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
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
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
let mut t_31: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_32: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_33: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_34: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_35: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_36: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_37: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_38: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_39: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_40: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_45: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_46: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_47: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_48: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_49: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_50: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_51: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_52: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_54: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_66: u8 = 0u8;
let mut v_67: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_68: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_69: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_70: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_71: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_72: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_73: Arc<str> = Arc::<str>::from("");
let mut v_74: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_75: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_86: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_89: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut v_94: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut v_96: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_97: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_98: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_99: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_100: Arc<Vec<Tstrata_types_QueryId>> = Arc::new(Vec::new());
let mut x_101: Tstd_Set_c7d60269 = Tstd_Set_c7d60269::__nm_zero();
let mut t_102: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_103: Arc<Vec<Tstd_Tuple2_81d8a9a3>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_106: Tstd_Tuple2_81d8a9a3 = Tstd_Tuple2_81d8a9a3::__nm_zero();
let mut t_107: u64 = 0u64;
let mut t_108: u64 = 0u64;
let mut t_110: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_111: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut v_112: Tstrata_kernel_query_plan_IndexPlan = Tstrata_kernel_query_plan_IndexPlan::__nm_zero();
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_115: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_116: u8 = 0u8;
let mut t_117: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_118: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_119: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_120: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_121: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_122: Tstrata_kernel_query_plan_QueryPlan = Tstrata_kernel_query_plan_QueryPlan::__nm_zero();
let mut r_123: u8 = 0u8;
let mut t_124: u8 = 0u8;
let mut t_125: u8 = 0u8;
let mut t_126: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: u32 = 0u32;
let mut t_135: Big = Big::default();
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_149: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_150: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = Arc::new(Vec::<Tstrata_types_QueryId>::new());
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
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
v_15 = __f4.clone();
v_16 = __f5.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_26 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_27 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_28 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_29 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_30 = __f0.clone();
t_31 = v_30.f_0.clone();
r_100 = { let mut __t = t_2; let __v = t_31; __nm_push("strata.kernel.query_plan.scan_warnings", &mut __t, __v); __t };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_32 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_33 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_34 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_35 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_36 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_37 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_38 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_39 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_40 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_45 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_46 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_47 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_48 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_49 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_50 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_51 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_52 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_55 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_58 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_61 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_64 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_67 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_68 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_69 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_70 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_71 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_72 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_73 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_74 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_75 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_78 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_79 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
v_82 = __f2.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
v_86 = __f3.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
v_89 = __f2.clone();
v_90 = __f3.clone();
v_91 = __f4.clone();
v_92 = __f5.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_95 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_96 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_97 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_98 = __f0.clone();
r_100 = t_2;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_99 = __f0.clone();
r_100 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_100;
t_4 = (t_4).wrapping_add(1u64);
}
x_101 = k_std_set_of_array_10c7edea_u(t_0, t_2);
t_102 = a1.f_8.clone();
t_103 = k_std_map_entries_0d6dd72b(t_102);
t_104 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_105 = t_104;
t_107 = 0u64;
t_108 = (t_103.len() as u64);
'l_L_109: loop {
__nm_tick("strata.kernel.query_plan.scan_warnings");
if ((((t_107) >= (t_108)) as u8)) != 0 {
break 'l_L_109;
} else {
}
t_106 = t_103[__nm_ix(t_107)].clone();
t_110 = t_106.f_1.clone();
x_111 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a1.clone(), t_110);
{ let __nm_s = x_111;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_QueryPlan::C0 => {
r_150 = t_105;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C1(__f0) => {
v_112 = __f0.clone();
r_150 = t_105;
}
__nm_Tstrata_kernel_query_plan_QueryPlan::C2(__f0) => {
v_113 = __f0.clone();
t_114 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_115 = t_106.f_0.clone();
t_116 = k_std_set_has_75815149_u(t_114, x_101.clone(), t_115);
t_117 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_118 = a0.f_8.clone();
t_119 = t_106.f_0.clone();
t_120 = k_std_map_get_44a7418e_u(t_117, t_118, t_119);
{ let __nm_s = t_120;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_123 = 0u8;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_query_plan_plan_query_4ad84954_u(a0.clone(), v_121);
r_123 = k_strata_kernel_query_plan_QueryPlan_is_sc_086c9319(t_122);
}
_ => {
__nm_trap();
}
}
}
t_124 = ((r_123) ^ (1u8));
t_125 = ((t_116) | (t_124));
if (t_125) != 0 {
t_126 = t_106.f_0.clone();
t_127 = t_126.f_0.clone();
t_128 = __nm_cat(&*(Arc::<str>::from("query-plan:")), &*(t_127));
t_129 = t_106.f_0.clone();
t_130 = t_129.f_0.clone();
t_131 = t_106.f_1.clone();
t_132 = t_131.f_1.clone();
t_133 = t_132.f_0.clone();
t_134 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_135 = __nm_bofu(((t_134) as u128));
t_136 = __nm_bdec(t_135);
t_137 = t_106.f_1.clone();
t_138 = k_strata_kernel_query_plan_plan_hint_8300d443_u(a1.clone(), t_137);
t_139 = __nm_cat(&*(Arc::<str>::from(". To serve it from an index: ")), &*(t_138));
t_140 = __nm_cat(&*(v_113), &*(t_139));
t_141 = __nm_cat(&*(Arc::<str>::from(" records, because ")), &*(t_140));
t_142 = __nm_cat(&*(t_136), &*(t_141));
t_143 = __nm_cat(&*(Arc::<str>::from(", which reads every record of the type and is refused above ")), &*(t_142));
t_144 = __nm_cat(&*(t_133), &*(t_143));
t_145 = __nm_cat(&*(Arc::<str>::from(" is served by a scan of ")), &*(t_144));
t_146 = __nm_cat(&*(t_130), &*(t_145));
t_147 = __nm_cat(&*(Arc::<str>::from("warning: query ")), &*(t_146));
t_148 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_128, t_147);
r_149 = { let mut __t = t_105; let __v = t_148; __nm_push("strata.kernel.query_plan.scan_warnings", &mut __t, __v); __t };
} else {
r_149 = t_105;
}
r_150 = r_149;
}
_ => {
__nm_trap();
}
}
}
t_105 = r_150;
t_107 = (t_107).wrapping_add(1u64);
}
return t_105;
}

