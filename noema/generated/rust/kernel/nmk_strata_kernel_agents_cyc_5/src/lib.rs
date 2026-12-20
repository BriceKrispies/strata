#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_char_cyc_4::*;
use nmk_std_char_cyc_5::*;
use nmk_std_char_cyc_6::*;
use nmk_std_char_cyc_7::*;
use nmk_std_char_cyc_8::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub struct Tstd_Map_36675cd5 {
pub f_0: Arc<Vec<Tstd_Tuple2_3e7f2940>>,
}

impl Tstd_Map_36675cd5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_19c89ba9 {
C0,
C1(Tstrata_kernel_blocks_ValueType),
}
#[derive(Clone)]
pub struct Tstd_Option_19c89ba9 { pub v: Arc<__nm_Tstd_Option_19c89ba9> }

impl Tstd_Option_19c89ba9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) } }
}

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
pub enum __nm_Tstd_Option_598fb299 {
C0,
C1(Tstrata_kernel_evolution_Projection),
}
#[derive(Clone)]
pub struct Tstd_Option_598fb299 { pub v: Arc<__nm_Tstd_Option_598fb299> }

impl Tstd_Option_598fb299 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C0) } }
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
pub struct Tstd_Tuple2_0828bfdf {
pub f_0: Tstrata_kernel_blocks_Walk,
pub f_1: Big,
}

impl Tstd_Tuple2_0828bfdf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0828bfdf { f_0: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 }, f_1: Big::default() } }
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
pub struct Tstd_Tuple2_3e7f2940 {
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_blocks_ValueType,
}

impl Tstd_Tuple2_3e7f2940 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3e7f2940 { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_44eaf6ca {
pub f_0: Tstd_Option_dd0b56c6,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_44eaf6ca {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_44eaf6ca { f_0: Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) }, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_4ed55efb {
pub f_0: Tstd_Option_ac72a09a,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_4ed55efb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4ed55efb { f_0: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_866c813d {
pub f_0: Tstrata_kernel_dependencies_DependentId,
pub f_1: Tstd_Tuple2_8f02d251,
}

impl Tstd_Tuple2_866c813d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_866c813d { f_0: Tstrata_kernel_dependencies_DependentId { v: Arc::new(__nm_Tstrata_kernel_dependencies_DependentId::C0(Tstrata_types_QueryId { f_0: Arc::<str>::from("") })) }, f_1: Tstd_Tuple2_8f02d251 { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") } } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8f05bd60 {
pub f_0: Arc<Vec<Tstd_Tuple2_2095af4f>>,
pub f_1: Arc<Vec<Tstrata_kernel_transition_Violation>>,
}

impl Tstd_Tuple2_8f05bd60 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8f05bd60 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9e2e33cb {
pub f_0: Tstd_Option_19c89ba9,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_9e2e33cb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9e2e33cb { f_0: Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) }, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_aaaa6434 {
pub f_0: u8,
pub f_1: Tstrata_kernel_blocks_Walk,
}

impl Tstd_Tuple2_aaaa6434 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple3_9e400f66 {
pub f_0: Big,
pub f_1: Arc<Vec<Tstd_Tuple2_2095af4f>>,
pub f_2: Arc<Vec<Tstrata_kernel_transition_Violation>>,
}

impl Tstd_Tuple3_9e400f66 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_9e400f66 { f_0: Big::default(), f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_blocks_Analysis {
pub f_0: Arc<Vec<Arc<str>>>,
pub f_1: Tstd_Set_284063f7,
pub f_2: Tstd_Map_36675cd5,
}

impl Tstrata_kernel_blocks_Analysis {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_blocks_ValueType {
C0,
C1,
C2,
C3,
}
#[derive(Clone)]
pub struct Tstrata_kernel_blocks_ValueType { pub v: Arc<__nm_Tstrata_kernel_blocks_ValueType> }

impl Tstrata_kernel_blocks_ValueType {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_blocks_Walk {
pub f_0: Tstrata_kernel_blocks_Analysis,
pub f_1: Big,
pub f_2: u8,
}

impl Tstrata_kernel_blocks_Walk {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_blocks_Walk { f_0: Tstrata_kernel_blocks_Analysis { f_0: Arc::new(Vec::new()), f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_36675cd5 { f_0: Arc::new(Vec::new()) } }, f_1: Big::default(), f_2: 0u8 } }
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
pub struct Tstrata_kernel_rules_Failure {
pub f_0: Tstrata_types_Check,
pub f_1: Tstrata_types_ErrorKind,
}

impl Tstrata_kernel_rules_Failure {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Failure { f_0: Tstrata_types_Check { f_0: Arc::<str>::from(""), f_1: 0u8, f_2: Arc::<str>::from("") }, f_1: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_rules_Validation {
pub f_0: Arc<Vec<Tstrata_types_Check>>,
pub f_1: Arc<Vec<Tstrata_kernel_rules_Failure>>,
}

impl Tstrata_kernel_rules_Validation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Validation { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_54386b6a {
C0(Tstd_Tuple2_8f05bd60),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_54386b6a { pub v: Arc<__nm_Tstrata_types_Result_54386b6a> }

impl Tstrata_types_Result_54386b6a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C0(Tstd_Tuple2_8f05bd60 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_bdeb424f {
C0(Tstrata_kernel_rules_Validation),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_bdeb424f { pub v: Arc<__nm_Tstrata_types_Result_bdeb424f> }

impl Tstrata_types_Result_bdeb424f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(Tstrata_kernel_rules_Validation { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) })) } }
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

pub fn k_std_array_bsearch_a56c755a_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>, mut a2: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a3: Tstd_Tuple2_8c5ecf16) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_f4f9f1e0_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_a997ae0b_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a3: Arc<str>) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_293c04c9_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_go_293c04c9_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>, mut a2: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a3: Arc<str>, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> = (Arc::new(|_p0: Arc<str>| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_3e7f2940| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut tcp_a3: Arc<str> = Arc::<str>::from("");
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_bsearch_go_f4f9f1e0_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>, mut a2: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a3: Tstd_Tuple2_8c5ecf16, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut t_8: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16> = (Arc::new(|_p0: Tstd_Tuple2_7892ccf0| -> Tstd_Tuple2_8c5ecf16 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>);
let mut tcp_a2: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut tcp_a3: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut tcp_a4: Big = Big::default();
let mut tcp_a5: Big = Big::default();
'l_tail: loop {
__nm_tick("std.array.bsearch_go");
t_0 = __nm_ble(a5.clone(), a4.clone());
if (t_0) != 0 {
t_1 = __nm_bneg(a4);
t_2 = Big::S(1i64);
r_14 = __nm_bsub(t_1, t_2);
} else {
t_3 = __nm_badd(a4.clone(), a5.clone());
t_4 = Big::S(2i64);
if (__nm_beq(t_4.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("division by zero")));
} else {
}
x_5 = __nm_bediv(t_3, t_4);
t_6 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, x_5.clone())))) != 0 {
__nm_fail("std.array.bsearch_go", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = a2[__nm_ix(((__nm_btos(x_5.clone())) as u64))].clone();
t_8 = (&*(a1.clone()))(t_7);
t_9 = (&*(a0.clone()))(t_8);
t_10 = (&*(t_9))(a3.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_11 = Big::S(1i64);
t_12 = __nm_badd(x_5, t_11);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = t_12;
tcp_a5 = a5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
__nm_Tstd_Ordering::C1 => {
r_13 = x_5;
}
__nm_Tstd_Ordering::C2 => {
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = a4;
tcp_a5 = x_5;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
return r_14;
}
}

pub fn k_std_array_concat_023d3b52_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Arc<Vec<Tstd_Tuple2_295394a8>>) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_c79b5851_u(mut a0: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a1: Arc<Vec<Tstd_Tuple2_7892ccf0>>) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_concat_fe5d5ab2_u(mut a0: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a1: Arc<Vec<Tstd_Tuple2_3e7f2940>>) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_insert_at_06363829_u(mut a0: Arc<Vec<Tstd_Tuple2_3e7f2940>>, mut a1: Big, mut a2: Tstd_Tuple2_3e7f2940) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_fe5d5ab2_u(t_3, t_7);
}

pub fn k_std_array_insert_at_a6eea98f_u(mut a0: Arc<Vec<Tstd_Tuple2_7892ccf0>>, mut a1: Big, mut a2: Tstd_Tuple2_7892ccf0) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.insert_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = { let mut __t = t_2; let __v = a2; __nm_push("std.array.insert_at", &mut __t, __v); __t };
t_4 = __nm_bofu((((a0.len() as u64)) as u128));
t_5 = __nm_bsub(t_4, a1.clone());
t_6 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), a1.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), a1.clone()), t_5.clone())))))))) != 0 {
__nm_fail("std.array.insert_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.insert_at", a0, ((__nm_btos(a1)) as u64), ((__nm_btos(t_5)) as u64));
return k_std_array_concat_c79b5851_u(t_3, t_7);
}

pub fn k_std_array_remove_at_915c62e7_u(mut a0: Arc<Vec<Tstd_Tuple2_295394a8>>, mut a1: Big) -> Arc<Vec<Tstd_Tuple2_295394a8>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (((__nm_blt(a1.clone(), Big::S(0i64))) | (((__nm_blt(t_1.clone(), t_0.clone())) | (__nm_blt(__nm_bsub(t_1.clone(), t_0.clone()), a1.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_2 = __nm_arr_slice("std.array.remove_at", a0.clone(), ((__nm_btos(t_0)) as u64), ((__nm_btos(a1.clone())) as u64));
t_3 = Big::S(1i64);
t_4 = __nm_badd(a1.clone(), t_3);
t_5 = __nm_bofu((((a0.len() as u64)) as u128));
t_6 = __nm_bsub(t_5, a1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("std.array.remove_at", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_10 = __nm_arr_slice("std.array.remove_at", a0, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
return k_std_array_concat_023d3b52_u(t_2, t_10);
}

pub fn k_std_fst_29541ab1(mut a0: Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16 {
return a0.f_0.clone();
}

pub fn k_std_fst_fe97520d(mut a0: Tstd_Tuple2_3e7f2940) -> Arc<str> {
return a0.f_0.clone();
}

fn k_std_map_empty_11ab1106__nm_init() -> Tstd_Map_36675cd5 {
let mut t_0: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_3e7f2940>::new());
return Tstd_Map_36675cd5 { f_0: t_0 };
}

pub fn k_std_map_empty_11ab1106() -> Tstd_Map_36675cd5 {
thread_local! { static __NM_C: Tstd_Map_36675cd5 = k_std_map_empty_11ab1106__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_map_entries_3287d3e9(mut a0: Tstd_Map_f6f6da5f) -> Arc<Vec<Tstd_Tuple2_7892ccf0>> {
return a0.f_0.clone();
}

pub fn k_std_map_entries_4d45aaab(mut a0: Tstd_Map_36675cd5) -> Arc<Vec<Tstd_Tuple2_3e7f2940>> {
return a0.f_0.clone();
}

pub fn k_std_map_get_16f2f139_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<str>) -> Tstd_Option_19c89ba9 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut t_6: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut r_7: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
x_0 = k_std_map_search_14818761_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_4d45aaab(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_6)) };
} else {
r_7 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}
return r_7;
}

pub fn k_std_map_get_c5c3c554_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16) -> Tstd_Option_598fb299 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut t_6: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut r_7: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
x_0 = k_std_map_search_07a28919_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_3287d3e9(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C1(t_6)) };
} else {
r_7 = Tstd_Option_598fb299 { v: Arc::new(__nm_Tstd_Option_598fb299::C0) };
}
return r_7;
}

pub fn k_std_map_get_d32902ca_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Option_cc8b1a0a {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Tuple2_295394a8 = Tstd_Tuple2_295394a8::__nm_zero();
let mut t_6: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut r_7: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_ea108baa(a1);
t_4 = __nm_bofu((((t_3.len() as u64)) as u128));
if (((__nm_blt(x_0.clone(), Big::S(0i64))) | (__nm_ble(t_4, x_0.clone())))) != 0 {
__nm_fail("std.map.get", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_5 = t_3[__nm_ix(((__nm_btos(x_0)) as u64))].clone();
t_6 = t_5.f_1.clone();
r_7 = Tstd_Option_cc8b1a0a { v: Arc::new(__nm_Tstd_Option_cc8b1a0a::C1(t_6)) };
} else {
r_7 = Tstd_Option_cc8b1a0a { v: Arc::new(__nm_Tstd_Option_cc8b1a0a::C0) };
}
return r_7;
}

pub fn k_std_map_insert_04ec931b_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<str>, mut a3: Tstrata_kernel_blocks_ValueType) -> Tstd_Map_36675cd5 {
let mut x_0: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_3e7f2940 = Tstd_Tuple2_3e7f2940::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_4d45aaab(a1.clone());
x_1 = k_std_map_search_14818761_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_3e7f2940 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_3e7f2940 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_06363829_u(x_0, t_8, t_9);
}
return Tstd_Map_36675cd5 { f_0: r_10 };
}

pub fn k_std_map_insert_6436cdb0_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16, mut a3: Tstrata_kernel_evolution_Projection) -> Tstd_Map_f6f6da5f {
let mut x_0: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Tstd_Tuple2_7892ccf0 = Tstd_Tuple2_7892ccf0::__nm_zero();
let mut r_10: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
x_0 = k_std_map_entries_3287d3e9(a1.clone());
x_1 = k_std_map_search_07a28919_u(a0, a1, a2.clone());
t_2 = Big::S(0i64);
t_3 = __nm_ble(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = Tstd_Tuple2_7892ccf0 { f_0: a2, f_1: a3 };
t_5 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(x_1.clone(), Big::S(0i64))) | (__nm_ble(t_5, x_1.clone())))) != 0 {
__nm_fail("std.map.insert", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_10 = { let mut __t = x_0; let __i = __nm_ix(((__nm_btos(x_1)) as u64)); let __v = t_4; __nm_set("std.map.insert", &mut __t, __i, __v); __t };
} else {
t_6 = __nm_bneg(x_1);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = Tstd_Tuple2_7892ccf0 { f_0: a2, f_1: a3 };
r_10 = k_std_array_insert_at_a6eea98f_u(x_0, t_8, t_9);
}
return Tstd_Map_f6f6da5f { f_0: r_10 };
}

pub fn k_std_map_keys_6a130b9c(mut a0: Tstd_Map_3fb0a56e) -> Arc<Vec<Tstrata_kernel_dependencies_DependentId>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_2: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_map_entries_ea108baa(a0);
t_1 = { (Arc::new(move |_a0: Tstd_Tuple2_295394a8| -> Tstrata_kernel_dependencies_DependentId { k_std_fst_c149a84f(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_295394a8) -> Tstrata_kernel_dependencies_DependentId>) };
t_2 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("std.map.keys");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
{ let __v = (&*(t_1.clone()))(t_0[__nm_ix(t_3)].clone()); __nm_push("std.map.keys", &mut t_2, __v); }
t_3 = (t_3).wrapping_add(1u64);
}
return t_2;
}

pub fn k_std_map_remove_0b98dd3d_u(mut a0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>, mut a1: Tstd_Map_3fb0a56e, mut a2: Tstrata_kernel_dependencies_DependentId) -> Tstd_Map_3fb0a56e {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstd_Tuple2_295394a8>> = Arc::new(Vec::new());
let mut r_5: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
x_0 = k_std_map_search_da43d36e_u(a0, a1.clone(), a2);
t_1 = Big::S(0i64);
t_2 = __nm_ble(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = k_std_map_entries_ea108baa(a1);
t_4 = k_std_array_remove_at_915c62e7_u(t_3, x_0);
r_5 = Tstd_Map_3fb0a56e { f_0: t_4 };
} else {
r_5 = a1;
}
return r_5;
}

pub fn k_std_map_search_07a28919_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>, mut a1: Tstd_Map_f6f6da5f, mut a2: Tstd_Tuple2_8c5ecf16) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16> = (Arc::new(|_p0: Tstd_Tuple2_7892ccf0| -> Tstd_Tuple2_8c5ecf16 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>);
let mut t_1: Arc<Vec<Tstd_Tuple2_7892ccf0>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_7892ccf0| -> Tstd_Tuple2_8c5ecf16 { k_std_fst_29541ab1(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_7892ccf0) -> Tstd_Tuple2_8c5ecf16>) };
t_1 = k_std_map_entries_3287d3e9(a1);
return k_std_array_bsearch_a56c755a_u(a0, t_0, t_1, a2);
}

pub fn k_std_map_search_14818761_u(mut a0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>, mut a1: Tstd_Map_36675cd5, mut a2: Arc<str>) -> Big {
let mut t_0: Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_3e7f2940| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_3e7f2940>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstd_Tuple2_3e7f2940| -> Arc<str> { k_std_fst_fe97520d(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_3e7f2940) -> Arc<str>>) };
t_1 = k_std_map_entries_4d45aaab(a1);
return k_std_array_bsearch_a997ae0b_u(a0, t_0, t_1, a2);
}

pub fn k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_blocks_MAX_NODES_e499c4f3(mut a0: u8) -> Big {
return Big::S(5000i64);
}

pub fn k_strata_kernel_blocks_MAX_PROBLEMS_8095407d(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_blocks_ValueType_as_str_72618c32(mut a0: Tstrata_kernel_blocks_ValueType) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_0 = Arc::<str>::from("str");
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_0 = Arc::<str>::from("int");
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_0 = Arc::<str>::from("bool");
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_0 = Arc::<str>::from("time");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_blocks_ValueType_eq_96df0bed_u(mut a0: Tstrata_kernel_blocks_ValueType, mut a1: Tstrata_kernel_blocks_ValueType) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_0 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_2 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_blocks_ValueType::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_blocks_ValueType::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_blocks_ValueType::C2 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_blocks_ValueType::C3 => {
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_kernel_blocks_ValueType_parse_8ea9a138(mut a0: Arc<str>) -> Tstd_Option_19c89ba9 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut r_8: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut r_9: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut r_10: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut r_11: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("str")));
if (t_0) != 0 {
t_1 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C0) };
r_11 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_1)) };
} else {
t_2 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("int")));
if (t_2) != 0 {
t_3 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C1) };
r_10 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_3)) };
} else {
t_4 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("bool")));
if (t_4) != 0 {
t_5 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C2) };
r_9 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_5)) };
} else {
t_6 = __nm_seq(&*(a0), &*(Arc::<str>::from("time")));
if (t_6) != 0 {
t_7 = Tstrata_kernel_blocks_ValueType { v: Arc::new(__nm_Tstrata_kernel_blocks_ValueType::C3) };
r_8 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C1(t_7)) };
} else {
r_8 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<str>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_8: u8 = 0u8;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_16: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_20: u8 = 0u8;
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_29: u8 = 0u8;
let mut r_30: u8 = 0u8;
let mut r_31: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_32: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_33: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_34: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_36: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Big = Big::default();
let mut r_39: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_44: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_45: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_46: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_47: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_48: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Big = Big::default();
let mut r_51: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_56: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_57: Big = Big::default();
let mut t_58: u8 = 0u8;
let mut t_59: Big = Big::default();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_64: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_65: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_66: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut r_70: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_71: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_72: u8 = 0u8;
let mut t_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_76: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_77: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_78: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_79: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_80: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_81: u8 = 0u8;
let mut v_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut v_84: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_85: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_86: u8 = 0u8;
let mut r_87: u8 = 0u8;
let mut r_88: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_89: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_90: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_91: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_92: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_93: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_94: Big = Big::default();
let mut t_95: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_96: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_97: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_98: u64 = 0u64;
let mut t_99: u64 = 0u64;
let mut t_101: Big = Big::default();
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut x_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_107: u8 = 0u8;
let mut t_108: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_113: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_114: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_115: Big = Big::default();
let mut v_116: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_117: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_118: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_119: Big = Big::default();
let mut t_120: Big = Big::default();
let mut t_121: Big = Big::default();
let mut r_122: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_123: u8 = 0u8;
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_128: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_129: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_130: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_134: u8 = 0u8;
let mut t_135: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_136: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_137: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_138: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_139: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_140: u8 = 0u8;
let mut t_141: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_145: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_146: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_147: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_148: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_149: Arc<str> = Arc::<str>::from("");
let mut t_150: u8 = 0u8;
let mut t_151: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_152: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_153: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_154: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_155: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_156: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_157: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_158: u8 = 0u8;
let mut t_159: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut r_163: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_164: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_165: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_166: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_167: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_168: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_169: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_170: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_171: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_172: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_173: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_174: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
r_174 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_a108ffd7_u(t_5, v_4.clone(), Arc::<str>::from("type"));
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_173 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = v_7;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_8 = __f0.clone();
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_9 = __f0.clone();
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_10 = __f0.clone();
t_11 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("heading")));
if (t_11) != 0 {
t_12 = Arc::new(Vec::<Arc<str>>::new());
t_13 = { let mut __t = t_12; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::<str>::from("level"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("inlines"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_16 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_15, a2.clone());
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = k_std_map_get_a108ffd7_u(t_17, v_4.clone(), Arc::<str>::from("level"));
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_30 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_19 = __f0.clone();
{ let __nm_s = v_19;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_29 = 0u8;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_20 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_21 = __f0.clone();
t_22 = __nm_seq(&*(v_21.clone()), &*(Arc::<str>::from("2")));
t_23 = __nm_seq(&*(v_21.clone()), &*(Arc::<str>::from("3")));
t_24 = __nm_seq(&*(v_21), &*(Arc::<str>::from("4")));
t_25 = ((t_23) | (t_24));
r_29 = ((t_22) | (t_25));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_26 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_27 = __f0.clone();
r_29 = 0u8;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_28 = __f0.clone();
r_29 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
if (r_30) != 0 {
r_31 = x_16;
} else {
r_31 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_16, a2.clone(), Arc::<str>::from("the level of a heading is 2, 3 or 4"));
}
x_32 = r_31;
t_33 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_32, v_4, Arc::<str>::from("inlines"), a2.clone());
t_34 = t_33.f_0.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_39 = t_33.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_35 = __f0.clone();
t_36 = t_33.f_1.clone();
t_37 = __nm_cat(&*(a2), &*(Arc::<str>::from(".inlines")));
t_38 = Big::S(0i64);
r_39 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_36, v_35, t_37, t_38);
}
_ => {
__nm_trap();
}
}
}
r_169 = r_39;
} else {
t_40 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("paragraph")));
if (t_40) != 0 {
t_41 = Arc::new(Vec::<Arc<str>>::new());
t_42 = { let mut __t = t_41; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_43 = { let mut __t = t_42; let __v = Arc::<str>::from("inlines"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_44 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_43, a2.clone());
t_45 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_44, v_4, Arc::<str>::from("inlines"), a2.clone());
t_46 = t_45.f_0.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_51 = t_45.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_47 = __f0.clone();
t_48 = t_45.f_1.clone();
t_49 = __nm_cat(&*(a2), &*(Arc::<str>::from(".inlines")));
t_50 = Big::S(0i64);
r_51 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_48, v_47, t_49, t_50);
}
_ => {
__nm_trap();
}
}
}
r_168 = r_51;
} else {
t_52 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("quote")));
if (t_52) != 0 {
t_53 = Arc::new(Vec::<Arc<str>>::new());
t_54 = { let mut __t = t_53; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_55 = { let mut __t = t_54; let __v = Arc::<str>::from("blocks"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_56 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_55, a2.clone());
t_57 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_58 = __nm_ble(t_57, a3.clone());
if (t_58) != 0 {
t_59 = k_strata_kernel_blocks_MAX_QUOTE_DEPTH_10f00a7f(0u8);
t_60 = __nm_bdec(t_59);
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" deep")));
t_62 = __nm_cat(&*(Arc::<str>::from("quotes nest more than ")), &*(t_61));
r_71 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_56, a2, t_62);
} else {
t_63 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_56, v_4, Arc::<str>::from("blocks"), a2.clone());
t_64 = t_63.f_0.clone();
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_70 = t_63.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_65 = __f0.clone();
t_66 = t_63.f_1.clone();
t_67 = __nm_cat(&*(a2), &*(Arc::<str>::from(".blocks")));
t_68 = Big::S(1i64);
t_69 = __nm_badd(a3, t_68);
r_70 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(t_66, v_65, t_67, t_69);
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
r_167 = r_71;
} else {
t_72 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("list")));
if (t_72) != 0 {
t_73 = Arc::new(Vec::<Arc<str>>::new());
t_74 = { let mut __t = t_73; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_75 = { let mut __t = t_74; let __v = Arc::<str>::from("ordered"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_76 = { let mut __t = t_75; let __v = Arc::<str>::from("items"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_77 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_76, a2.clone());
t_78 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_79 = k_std_map_get_a108ffd7_u(t_78, v_4.clone(), Arc::<str>::from("ordered"));
{ let __nm_s = t_79;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_87 = 0u8;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_80 = __f0.clone();
{ let __nm_s = v_80;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_86 = 0u8;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_81 = __f0.clone();
r_86 = 1u8;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_82 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_83 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_84 = __f0.clone();
r_86 = 0u8;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_85 = __f0.clone();
r_86 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
}
_ => {
__nm_trap();
}
}
}
if (r_87) != 0 {
r_88 = x_77;
} else {
r_88 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_77, a2.clone(), Arc::<str>::from("ordered is not true or false"));
}
x_89 = r_88;
t_90 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_89, v_4, Arc::<str>::from("items"), a2.clone());
t_91 = t_90.f_0.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_122 = t_90.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_92 = __f0.clone();
t_93 = t_90.f_1.clone();
t_94 = Big::S(0i64);
t_95 = Tstd_Tuple2_0828bfdf { f_0: t_93, f_1: t_94 };
t_96 = t_95;
t_98 = 0u64;
t_99 = (v_92.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.blocks.Walk.block");
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = v_92[__nm_ix(t_98)].clone();
t_101 = t_96.f_1.clone();
t_102 = __nm_bdec(t_101);
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from("]")));
t_104 = __nm_cat(&*(Arc::<str>::from(".items[")), &*(t_103));
x_105 = __nm_cat(&*(a2.clone()), &*(t_104));
{ let __nm_s = t_97;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_106 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_106, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_107 = __f0.clone();
t_108 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_108, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_109 = __f0.clone();
t_110 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_110, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_111 = __f0.clone();
t_112 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_112, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_113 = __f0.clone();
t_114 = t_96.f_0.clone();
t_115 = Big::S(0i64);
r_118 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_114, v_113, x_105, t_115);
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_116 = __f0.clone();
t_117 = t_96.f_0.clone();
r_118 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_117, x_105, Arc::<str>::from("an item is not a list of inlines"));
}
_ => {
__nm_trap();
}
}
}
t_119 = t_96.f_1.clone();
t_120 = Big::S(1i64);
t_121 = __nm_badd(t_119, t_120);
t_96 = Tstd_Tuple2_0828bfdf { f_0: r_118, f_1: t_121 };
t_98 = (t_98).wrapping_add(1u64);
}
r_122 = t_96.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
r_166 = r_122;
} else {
t_123 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("code")));
if (t_123) != 0 {
t_124 = Arc::new(Vec::<Arc<str>>::new());
t_125 = { let mut __t = t_124; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_126 = { let mut __t = t_125; let __v = Arc::<str>::from("lang"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_127 = { let mut __t = t_126; let __v = Arc::<str>::from("text"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_128 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_127, a2.clone());
t_129 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_128, v_4.clone(), Arc::<str>::from("lang"), a2.clone());
t_130 = t_129.f_0.clone();
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_137 = t_129.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_131 = __f0.clone();
t_133 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_132(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_134 = k_std_str_all_chars_2cab6ee1_u(v_131, t_133);
if (t_134) != 0 {
r_136 = t_129.f_1.clone();
} else {
t_135 = t_129.f_1.clone();
r_136 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_135, a2.clone(), Arc::<str>::from("lang has a character that is not a letter or a digit"));
}
r_137 = r_136;
}
_ => {
__nm_trap();
}
}
}
x_138 = r_137;
t_139 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_138, v_4, Arc::<str>::from("text"), a2);
r_165 = t_139.f_1.clone();
} else {
t_140 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("figure")));
if (t_140) != 0 {
t_141 = Arc::new(Vec::<Arc<str>>::new());
t_142 = { let mut __t = t_141; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_143 = { let mut __t = t_142; let __v = Arc::<str>::from("src"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_144 = { let mut __t = t_143; let __v = Arc::<str>::from("alt"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
t_145 = { let mut __t = t_144; let __v = Arc::<str>::from("caption"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
x_146 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_145, a2.clone());
t_147 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_146, v_4.clone(), Arc::<str>::from("src"), a2.clone());
t_148 = t_147.f_0.clone();
{ let __nm_s = t_148;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_153 = t_147.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_149 = __f0.clone();
t_150 = k_strata_kernel_blocks_allowed_media_path_b879fa41(v_149);
if (t_150) != 0 {
r_152 = t_147.f_1.clone();
} else {
t_151 = t_147.f_1.clone();
r_152 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_151, a2.clone(), Arc::<str>::from("src is not a path under /media/"));
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
t_155 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_154, v_4.clone(), Arc::<str>::from("alt"), a2.clone());
t_156 = t_155.f_1.clone();
t_157 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_156, v_4, Arc::<str>::from("caption"), a2);
r_164 = t_157.f_1.clone();
} else {
t_158 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("rule")));
if (t_158) != 0 {
t_159 = Arc::new(Vec::<Arc<str>>::new());
t_160 = { let mut __t = t_159; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.block", &mut __t, __v); __t };
r_163 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4, t_160, a2);
} else {
t_161 = k_strata_kernel_debug_str_366768f8(v_10);
t_162 = __nm_cat(&*(t_161), &*(Arc::<str>::from(" is not a block type")));
r_163 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_162);
}
r_164 = r_163;
}
r_165 = r_164;
}
r_166 = r_165;
}
r_167 = r_166;
}
r_168 = r_167;
}
r_169 = r_168;
}
r_172 = r_169;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_170 = __f0.clone();
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_171 = __f0.clone();
r_172 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
_ => {
__nm_trap();
}
}
}
r_173 = r_172;
}
_ => {
__nm_trap();
}
}
}
r_174 = r_173;
}
_ => {
__nm_trap();
}
}
}
return r_174;
}

pub fn k_strata_kernel_blocks_Walk_block_bdf8931a_u_l_132(mut a0: u32) -> u8 {
return k_std_char_is_ascii_alnum_1395ebdd(a0);
}

pub fn k_strata_kernel_blocks_Walk_blocks_df8edcae_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<str>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_2: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_10: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_19: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = Tstd_Tuple2_0828bfdf { f_0: a0, f_1: t_0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.blocks.Walk.blocks");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = t_2.f_0.clone();
t_8 = t_7.f_2.clone();
if (t_8) != 0 {
r_19 = t_2.f_0.clone();
} else {
t_9 = t_2.f_0.clone();
t_10 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_9, a2.clone());
t_11 = t_10.f_0.clone();
if (t_11) != 0 {
t_12 = t_10.f_1.clone();
t_13 = t_2.f_1.clone();
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from("]")));
t_16 = __nm_cat(&*(Arc::<str>::from("[")), &*(t_15));
t_17 = __nm_cat(&*(a2.clone()), &*(t_16));
r_18 = k_strata_kernel_blocks_Walk_block_bdf8931a_u(t_12, t_3, t_17, a3.clone());
} else {
r_18 = t_10.f_1.clone();
}
r_19 = r_18;
}
t_20 = t_2.f_1.clone();
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_19, f_1: t_22 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0.clone();
}

pub fn k_strata_kernel_blocks_Walk_count_522e591e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<str>) -> Tstd_Tuple2_aaaa6434 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_9: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_10: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_16: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
let mut t_17: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_20: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = Big::S(1i64);
x_2 = __nm_badd(t_0, t_1);
t_3 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_4 = __nm_blt(t_3, x_2.clone());
if (t_4) != 0 {
t_5 = a0.f_2.clone();
if (t_5) != 0 {
t_6 = a0.f_0.clone();
t_7 = a0.f_2.clone();
t_8 = Tstrata_kernel_blocks_Walk { f_0: t_6, f_1: x_2, f_2: t_7 };
r_16 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_8 };
} else {
t_9 = a0.f_0.clone();
t_10 = Tstrata_kernel_blocks_Walk { f_0: t_9, f_1: x_2, f_2: 1u8 };
t_11 = k_strata_kernel_blocks_MAX_NODES_e499c4f3(0u8);
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" nodes")));
t_14 = __nm_cat(&*(Arc::<str>::from("the body holds more than ")), &*(t_13));
t_15 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_10, a1, t_14);
r_16 = Tstd_Tuple2_aaaa6434 { f_0: 0u8, f_1: t_15 };
}
r_20 = r_16;
} else {
t_17 = a0.f_0.clone();
t_18 = a0.f_2.clone();
t_19 = Tstrata_kernel_blocks_Walk { f_0: t_17, f_1: x_2, f_2: t_18 };
r_20 = Tstd_Tuple2_aaaa6434 { f_0: 1u8, f_1: t_19 };
}
return r_20;
}

pub fn k_strata_kernel_blocks_Walk_inline_803234a3_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstrata_types_Json, mut a2: Arc<str>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_8: u8 = 0u8;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_17: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_18: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_32: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_33: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_40: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_41: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_42: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut x_43: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Big = Big::default();
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut t_51: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_52: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_53: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut r_57: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_58: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_59: u8 = 0u8;
let mut t_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_63: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_64: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_65: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut t_67: u8 = 0u8;
let mut t_68: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_69: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_72: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_73: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_74: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut t_75: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_79: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_80: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_81: u8 = 0u8;
let mut t_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_86: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_87: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_88: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_89: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut t_90: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_91: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut t_92: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut x_94: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut t_95: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_96: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut r_97: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_98: Tstd_Tuple2_9e2e33cb = Tstd_Tuple2_9e2e33cb::__nm_zero();
let mut t_99: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_100: Arc<str> = Arc::<str>::from("");
let mut t_101: u8 = 0u8;
let mut t_102: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut v_103: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_104: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_105: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_106: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_107: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut x_108: Tstd_Option_19c89ba9 = Tstd_Option_19c89ba9::__nm_zero();
let mut t_109: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_110: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut x_111: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut t_112: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_113: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_114: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_115: Big = Big::default();
let mut t_116: u8 = 0u8;
let mut x_117: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_118: Tstrata_kernel_blocks_ValueType = Tstrata_kernel_blocks_ValueType::__nm_zero();
let mut t_119: u8 = 0u8;
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut r_128: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_129: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_130: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_131: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_132: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_133: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut r_136: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_137: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_138: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_139: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_140: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_141: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_142: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_143: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_144: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
r_144 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("is not an object"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_std_map_get_a108ffd7_u(t_5, v_4.clone(), Arc::<str>::from("type"));
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_143 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = v_7;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_8 = __f0.clone();
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_9 = __f0.clone();
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_10 = __f0.clone();
t_11 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("text")));
t_12 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("code")));
t_13 = ((t_11) | (t_12));
if (t_13) != 0 {
t_14 = Arc::new(Vec::<Arc<str>>::new());
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = Arc::<str>::from("text"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
x_17 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_16, a2.clone());
t_18 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_17, v_4, Arc::<str>::from("text"), a2);
r_139 = t_18.f_1.clone();
} else {
t_19 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("em")));
t_20 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("strong")));
t_21 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("link")));
t_22 = ((t_20) | (t_21));
t_23 = ((t_19) | (t_22));
if (t_23) != 0 {
t_24 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("link")));
if (t_24) != 0 {
t_25 = Arc::new(Vec::<Arc<str>>::new());
t_26 = { let mut __t = t_25; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = Arc::<str>::from("href"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = Arc::<str>::from("children"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
r_32 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_28, a2.clone());
} else {
t_29 = Arc::new(Vec::<Arc<str>>::new());
t_30 = { let mut __t = t_29; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_31 = { let mut __t = t_30; let __v = Arc::<str>::from("children"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
r_32 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_31, a2.clone());
}
x_33 = r_32;
t_34 = __nm_seq(&*(v_10), &*(Arc::<str>::from("link")));
if (t_34) != 0 {
t_35 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_33, v_4.clone(), Arc::<str>::from("href"), a2.clone());
t_36 = t_35.f_0.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_41 = t_35.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_37 = __f0.clone();
t_38 = k_strata_kernel_blocks_allowed_href_4ab67ea3(v_37);
if (t_38) != 0 {
r_40 = t_35.f_1.clone();
} else {
t_39 = t_35.f_1.clone();
r_40 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_39, a2.clone(), Arc::<str>::from("a link carries a web (http, https) or mail (mailto) address, a path of the site or a fragment"));
}
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
} else {
r_42 = x_33;
}
x_43 = r_42;
t_44 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_45 = __nm_ble(t_44, a3.clone());
if (t_45) != 0 {
t_46 = k_strata_kernel_blocks_MAX_INLINE_DEPTH_b9715c84(0u8);
t_47 = __nm_bdec(t_46);
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(" deep")));
t_49 = __nm_cat(&*(Arc::<str>::from("inline elements nest more than ")), &*(t_48));
r_58 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_43, a2, t_49);
} else {
t_50 = k_strata_kernel_blocks_Walk_list_1063085f_u(x_43, v_4, Arc::<str>::from("children"), a2.clone());
t_51 = t_50.f_0.clone();
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_dd0b56c6::C0 => {
r_57 = t_50.f_1.clone();
}
__nm_Tstd_Option_dd0b56c6::C1(__f0) => {
v_52 = __f0.clone();
t_53 = t_50.f_1.clone();
t_54 = __nm_cat(&*(a2), &*(Arc::<str>::from(".children")));
t_55 = Big::S(1i64);
t_56 = __nm_badd(a3, t_55);
r_57 = k_strata_kernel_blocks_Walk_inlines_ea71072e_u(t_53, v_52, t_54, t_56);
}
_ => {
__nm_trap();
}
}
}
r_58 = r_57;
}
r_138 = r_58;
} else {
t_59 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("token")));
if (t_59) != 0 {
t_60 = Arc::new(Vec::<Arc<str>>::new());
t_61 = { let mut __t = t_60; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_62 = { let mut __t = t_61; let __v = Arc::<str>::from("name"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
x_63 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_62, a2.clone());
t_64 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_63, v_4, Arc::<str>::from("name"), a2.clone());
t_65 = t_64.f_0.clone();
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_80 = t_64.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_66 = __f0.clone();
t_67 = k_strata_kernel_blocks_is_name_8ec86330(v_66.clone());
if (t_67) != 0 {
t_68 = t_64.f_1.clone();
t_69 = t_68.f_0.clone();
t_70 = t_69.f_0.clone();
t_71 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_72 = t_69.f_1.clone();
t_73 = k_std_set_insert_9d1a40e7_u(t_71, t_72, v_66);
t_74 = t_69.f_2.clone();
t_75 = Tstrata_kernel_blocks_Analysis { f_0: t_70, f_1: t_73, f_2: t_74 };
t_76 = t_68.f_1.clone();
t_77 = t_68.f_2.clone();
r_79 = Tstrata_kernel_blocks_Walk { f_0: t_75, f_1: t_76, f_2: t_77 };
} else {
t_78 = t_64.f_1.clone();
r_79 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_78, a2, Arc::<str>::from("the name of a token is lower-case letters, digits and underscores, beginning with a letter"));
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
r_137 = r_80;
} else {
t_81 = __nm_seq(&*(v_10.clone()), &*(Arc::<str>::from("value")));
if (t_81) != 0 {
t_82 = Arc::new(Vec::<Arc<str>>::new());
t_83 = { let mut __t = t_82; let __v = Arc::<str>::from("type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_84 = { let mut __t = t_83; let __v = Arc::<str>::from("name"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
t_85 = { let mut __t = t_84; let __v = Arc::<str>::from("value_type"); __nm_push("strata.kernel.blocks.Walk.inline", &mut __t, __v); __t };
x_86 = k_strata_kernel_blocks_Walk_only_4e8a9c27_u(a0, v_4.clone(), t_85, a2.clone());
t_87 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(x_86, v_4.clone(), Arc::<str>::from("name"), a2.clone());
t_88 = t_87.f_1.clone();
t_89 = k_strata_kernel_blocks_Walk_string_0ec854f2_u(t_88, v_4, Arc::<str>::from("value_type"), a2.clone());
t_90 = t_89.f_0.clone();
{ let __nm_s = t_90;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_91 = Tstd_Option_19c89ba9 { v: Arc::new(__nm_Tstd_Option_19c89ba9::C0) };
t_92 = t_89.f_1.clone();
r_98 = Tstd_Tuple2_9e2e33cb { f_0: t_91, f_1: t_92 };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_93 = __f0.clone();
x_94 = k_strata_kernel_blocks_ValueType_parse_8ea9a138(v_93);
{ let __nm_s = x_94.clone();
match &*__nm_s.v {
__nm_Tstd_Option_19c89ba9::C0 => {
t_95 = t_89.f_1.clone();
r_97 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_95, a2.clone(), Arc::<str>::from("value_type is str, int, bool or time"));
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
v_96 = __f0.clone();
r_97 = t_89.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
r_98 = Tstd_Tuple2_9e2e33cb { f_0: x_94, f_1: r_97 };
}
_ => {
__nm_trap();
}
}
}
t_99 = t_87.f_0.clone();
{ let __nm_s = t_99;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_133 = r_98.f_1.clone();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_100 = __f0.clone();
t_101 = k_strata_kernel_blocks_is_name_8ec86330(v_100.clone());
if (t_101) != 0 {
t_102 = r_98.f_0.clone();
{ let __nm_s = t_102;
match &*__nm_s.v {
__nm_Tstd_Option_19c89ba9::C0 => {
r_130 = r_98.f_1.clone();
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
v_103 = __f0.clone();
t_104 = r_98.f_1.clone();
t_105 = t_104.f_0.clone();
t_106 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_107 = t_105.f_2.clone();
x_108 = k_std_map_get_16f2f139_u(t_106, t_107, v_100.clone());
t_109 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_110 = t_105.f_2.clone();
x_111 = k_std_map_insert_04ec931b_u(t_109, t_110, v_100.clone(), v_103.clone());
t_112 = t_105.f_0.clone();
t_113 = t_105.f_1.clone();
t_114 = Tstrata_kernel_blocks_Analysis { f_0: t_112, f_1: t_113, f_2: x_111 };
t_115 = t_104.f_1.clone();
t_116 = t_104.f_2.clone();
x_117 = Tstrata_kernel_blocks_Walk { f_0: t_114, f_1: t_115, f_2: t_116 };
{ let __nm_s = x_108;
match &*__nm_s.v {
__nm_Tstd_Option_19c89ba9::C0 => {
r_129 = x_117;
}
__nm_Tstd_Option_19c89ba9::C1(__f0) => {
v_118 = __f0.clone();
t_119 = k_strata_kernel_blocks_ValueType_eq_96df0bed_u(v_118.clone(), v_103.clone());
if (t_119) != 0 {
r_128 = x_117;
} else {
t_120 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_103);
t_121 = k_strata_kernel_blocks_ValueType_as_str_72618c32(v_118);
t_122 = __nm_cat(&*(t_121), &*(Arc::<str>::from(" before")));
t_123 = __nm_cat(&*(Arc::<str>::from(" here and as ")), &*(t_122));
t_124 = __nm_cat(&*(t_120), &*(t_123));
t_125 = __nm_cat(&*(Arc::<str>::from(" is placed as ")), &*(t_124));
t_126 = __nm_cat(&*(v_100), &*(t_125));
t_127 = __nm_cat(&*(Arc::<str>::from("the value ")), &*(t_126));
r_128 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(x_117, a2, t_127);
}
r_129 = r_128;
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
r_132 = r_130;
} else {
t_131 = r_98.f_1.clone();
r_132 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_131, a2, Arc::<str>::from("the name of a value is lower-case letters, digits and underscores, beginning with a letter"));
}
r_133 = r_132;
}
_ => {
__nm_trap();
}
}
}
r_136 = r_133;
} else {
t_134 = k_strata_kernel_debug_str_366768f8(v_10);
t_135 = __nm_cat(&*(t_134), &*(Arc::<str>::from(" is not an inline type")));
r_136 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, t_135);
}
r_137 = r_136;
}
r_138 = r_137;
}
r_139 = r_138;
}
r_142 = r_139;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_140 = __f0.clone();
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_141 = __f0.clone();
r_142 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a2, Arc::<str>::from("has no type"));
}
_ => {
__nm_trap();
}
}
}
r_143 = r_142;
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
}
_ => {
__nm_trap();
}
}
}
return r_144;
}

pub fn k_strata_kernel_blocks_Walk_inlines_ea71072e_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<Vec<Tstrata_types_Json>>, mut a2: Arc<str>, mut a3: Big) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Big = Big::default();
let mut t_1: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_2: Tstd_Tuple2_0828bfdf = Tstd_Tuple2_0828bfdf::__nm_zero();
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_10: Tstd_Tuple2_aaaa6434 = Tstd_Tuple2_aaaa6434::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut r_18: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_19: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = Tstd_Tuple2_0828bfdf { f_0: a0, f_1: t_0 };
t_2 = t_1;
t_4 = 0u64;
t_5 = (a1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.blocks.Walk.inlines");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a1[__nm_ix(t_4)].clone();
t_7 = t_2.f_0.clone();
t_8 = t_7.f_2.clone();
if (t_8) != 0 {
r_19 = t_2.f_0.clone();
} else {
t_9 = t_2.f_0.clone();
t_10 = k_strata_kernel_blocks_Walk_count_522e591e_u(t_9, a2.clone());
t_11 = t_10.f_0.clone();
if (t_11) != 0 {
t_12 = t_10.f_1.clone();
t_13 = t_2.f_1.clone();
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from("]")));
t_16 = __nm_cat(&*(Arc::<str>::from("[")), &*(t_15));
t_17 = __nm_cat(&*(a2.clone()), &*(t_16));
r_18 = k_strata_kernel_blocks_Walk_inline_803234a3_u(t_12, t_3, t_17, a3.clone());
} else {
r_18 = t_10.f_1.clone();
}
r_19 = r_18;
}
t_20 = t_2.f_1.clone();
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
t_2 = Tstd_Tuple2_0828bfdf { f_0: r_19, f_1: t_22 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2.f_0.clone();
}

pub fn k_strata_kernel_blocks_Walk_list_1063085f_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstd_Tuple2_44eaf6ca {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut t_2: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_10: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_21: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut v_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstd_Option_dd0b56c6 = Tstd_Option_dd0b56c6::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_27: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
let mut r_28: Tstd_Tuple2_44eaf6ca = Tstd_Tuple2_44eaf6ca::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
t_2 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_3 = __nm_cat(&*(Arc::<str>::from("has no ")), &*(a2));
t_4 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_3);
r_28 = Tstd_Tuple2_44eaf6ca { f_0: t_2, f_1: t_4 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_5 = __f0.clone();
{ let __nm_s = v_5;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_6 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_7 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_8 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_7);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_6, f_1: t_8 };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_11 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_12 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_11);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_10, f_1: t_12 };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_13 = __f0.clone();
t_14 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_15 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_16 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_15);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_14, f_1: t_16 };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_17 = __f0.clone();
t_18 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_19 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_20 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_19);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_18, f_1: t_20 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_21 = __f0.clone();
t_22 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C1(v_21)) };
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_22, f_1: a0 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_23 = __f0.clone();
t_24 = Tstd_Option_dd0b56c6 { v: Arc::new(__nm_Tstd_Option_dd0b56c6::C0) };
t_25 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not a list")));
t_26 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_25);
r_27 = Tstd_Tuple2_44eaf6ca { f_0: t_24, f_1: t_26 };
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

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<Vec<Arc<str>>>, mut a3: Arc<str>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_9: u8 = 0u8;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
t_0 = k_std_map_keys_8a6066dc(a1);
t_1 = a0;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.blocks.Walk.only");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_8 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_9 = k_std_array_any_2cbde623_u(t_8, a2.clone());
if (t_9) != 0 {
r_13 = t_1;
} else {
t_10 = k_strata_kernel_debug_str_366768f8(t_2);
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(", which its type does not")));
t_12 = __nm_cat(&*(Arc::<str>::from("has the member ")), &*(t_11));
r_13 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(t_1, a3.clone(), t_12);
}
t_1 = r_13;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_blocks_Walk_only_4e8a9c27_u_l_6(mut cp_7: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_7));
}

pub fn k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_kernel_blocks_Walk {
let mut t_0: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut t_12: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut r_15: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_0.clone();
t_2 = __nm_bofu((((t_1.len() as u64)) as u128));
t_3 = k_strata_kernel_blocks_MAX_PROBLEMS_8095407d(0u8);
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
t_5 = t_0.f_0.clone();
t_6 = __nm_cat(&*(Arc::<str>::from(": ")), &*(a2));
t_7 = __nm_cat(&*(a1), &*(t_6));
t_8 = __nm_cat(&*(Arc::<str>::from("at ")), &*(t_7));
t_9 = { let mut __t = t_5; let __v = t_8; __nm_push("strata.kernel.blocks.Walk.problem", &mut __t, __v); __t };
t_10 = t_0.f_1.clone();
t_11 = t_0.f_2.clone();
t_12 = Tstrata_kernel_blocks_Analysis { f_0: t_9, f_1: t_10, f_2: t_11 };
t_13 = a0.f_1.clone();
t_14 = a0.f_2.clone();
r_15 = Tstrata_kernel_blocks_Walk { f_0: t_12, f_1: t_13, f_2: t_14 };
} else {
r_15 = a0;
}
return r_15;
}

pub fn k_strata_kernel_blocks_Walk_string_0ec854f2_u(mut a0: Tstrata_kernel_blocks_Walk, mut a1: Tstd_Map_3e2222ea, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstd_Tuple2_4ed55efb {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_5: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_19: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut r_27: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
let mut r_28: Tstd_Tuple2_4ed55efb = Tstd_Tuple2_4ed55efb::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a1, a2.clone());
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
t_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_3 = __nm_cat(&*(Arc::<str>::from("has no ")), &*(a2));
t_4 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_3);
r_28 = Tstd_Tuple2_4ed55efb { f_0: t_2, f_1: t_4 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_5 = __f0.clone();
{ let __nm_s = v_5;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
t_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_7 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_8 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_7);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_6, f_1: t_8 };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_11 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_12 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_11);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_10, f_1: t_12 };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_13 = __f0.clone();
t_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_15 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_16 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_15);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_14, f_1: t_16 };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_17 = __f0.clone();
t_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_17)) };
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_19 = __f0.clone();
t_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_21 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_22 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_21);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_20, f_1: t_22 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_23 = __f0.clone();
t_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_25 = __nm_cat(&*(a2), &*(Arc::<str>::from(" is not text")));
t_26 = k_strata_kernel_blocks_Walk_problem_c09ad4a7_u(a0, a3, t_25);
r_27 = Tstd_Tuple2_4ed55efb { f_0: t_24, f_1: t_26 };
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

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3(mut a0: Arc<str>) -> u8 {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_16: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
x_0 = k_std_str_lower_ascii_e68674d5(a0.clone());
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("/"));
t_2 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("//"));
t_3 = ((t_2) ^ (1u8));
t_4 = ((t_1) & (t_3));
t_5 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("#"));
t_6 = k_std_str_starts_with_27c40306_u(x_0.clone(), Arc::<str>::from("https://"));
t_7 = k_std_str_starts_with_27c40306_u(x_0.clone(), Arc::<str>::from("http://"));
t_8 = k_std_str_starts_with_27c40306_u(x_0, Arc::<str>::from("mailto:"));
t_9 = ((t_7) | (t_8));
t_10 = ((t_6) | (t_9));
t_11 = ((t_5) | (t_10));
t_12 = ((t_4) | (t_11));
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_allowed_href_4ab67ea3_l_13(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_17 = k_std_str_any_chars_0109a723_u(a0, t_16);
t_18 = ((t_17) ^ (1u8));
return ((t_12) & (t_18));
}

pub fn k_strata_kernel_blocks_allowed_href_4ab67ea3_l_13(mut a0: u32) -> u8 {
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_14 = k_std_char_is_control_b4631d9b(a0);
if (t_14) != 0 {
r_15 = 1u8;
} else {
r_15 = k_std_char_is_whitespace_b1bb973e(a0);
}
return r_15;
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41(mut a0: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_20: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
t_0 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("/media/"));
t_1 = k_std_str_contains_d3ca5232_u(a0.clone(), Arc::<str>::from(".."));
t_2 = ((t_1) ^ (1u8));
t_20 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_allowed_media_path_b879fa41_l_3(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_21 = k_std_str_all_chars_2cab6ee1_u(a0, t_20);
t_22 = ((t_2) & (t_21));
return ((t_0) & (t_22));
}

pub fn k_strata_kernel_blocks_allowed_media_path_b879fa41_l_3(mut a0: u32) -> u8 {
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: u8 = 0u8;
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_4 = k_std_char_is_ascii_alnum_1395ebdd(a0);
if (t_4) != 0 {
r_19 = 1u8;
} else {
t_5 = k_std_char_code_b1b749bb(a0);
t_6 = Big::S(47i64);
t_7 = __nm_beq(t_5, t_6);
if (t_7) != 0 {
r_18 = 1u8;
} else {
t_8 = k_std_char_code_b1b749bb(a0);
t_9 = Big::S(45i64);
t_10 = __nm_beq(t_8, t_9);
if (t_10) != 0 {
r_17 = 1u8;
} else {
t_11 = k_std_char_code_b1b749bb(a0);
t_12 = Big::S(95i64);
t_13 = __nm_beq(t_11, t_12);
if (t_13) != 0 {
r_16 = 1u8;
} else {
t_14 = k_std_char_code_b1b749bb(a0);
t_15 = Big::S(46i64);
r_16 = __nm_beq(t_14, t_15);
}
r_17 = r_16;
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_blocks_analyse_7967b7b1(mut a0: Arc<str>) -> Tstrata_kernel_blocks_Analysis {
let mut x_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_1: Tstd_Map_36675cd5 = Tstd_Map_36675cd5::__nm_zero();
let mut x_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_4: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_5: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_6: Big = Big::default();
let mut x_7: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
let mut v_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_22: Big = Big::default();
let mut t_23: Tstrata_kernel_blocks_Walk = Tstrata_kernel_blocks_Walk::__nm_zero();
let mut v_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_25: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_29: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut r_30: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
x_0 = k_std_set_empty_f00da84b();
x_1 = k_std_map_empty_11ab1106();
x_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = { let mut __t = x_2.clone(); let __v = Arc::<str>::from("is not a list of blocks"); __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
x_4 = Tstrata_kernel_blocks_Analysis { f_0: t_3, f_1: x_0.clone(), f_2: x_1.clone() };
t_5 = Tstrata_kernel_blocks_Analysis { f_0: x_2.clone(), f_1: x_0.clone(), f_2: x_1.clone() };
t_6 = Big::S(0i64);
x_7 = Tstrata_kernel_blocks_Walk { f_0: t_5, f_1: t_6, f_2: 0u8 };
t_8 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_9 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_10 = __nm_blt(t_8, t_9);
if (t_10) != 0 {
t_11 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" bytes")));
t_14 = __nm_cat(&*(Arc::<str>::from("is longer than ")), &*(t_13));
t_15 = { let mut __t = x_2; let __v = t_14; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
r_30 = Tstrata_kernel_blocks_Analysis { f_0: t_15, f_1: x_0, f_2: x_1 };
} else {
t_16 = k_strata_kernel_json_from_str_23ac16b2(a0);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
v_17 = __f0.clone();
{ let __nm_s = v_17;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_25 = x_4;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_18 = __f0.clone();
r_25 = x_4;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_19 = __f0.clone();
r_25 = x_4;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_20 = __f0.clone();
r_25 = x_4;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_21 = __f0.clone();
t_22 = Big::S(0i64);
t_23 = k_strata_kernel_blocks_Walk_blocks_df8edcae_u(x_7, v_21, Arc::<str>::from(""), t_22);
r_25 = t_23.f_0.clone();
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_24 = __f0.clone();
r_25 = x_4;
}
_ => {
__nm_trap();
}
}
}
r_29 = r_25;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
v_26 = __f0.clone();
t_27 = __nm_cat(&*(Arc::<str>::from("is not JSON text: ")), &*(v_26));
t_28 = { let mut __t = x_2; let __v = t_27; __nm_push("strata.kernel.blocks.analyse", &mut __t, __v); __t };
r_29 = Tstrata_kernel_blocks_Analysis { f_0: t_28, f_1: x_0, f_2: x_1 };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_29;
}
return r_30;
}

pub fn k_strata_kernel_blocks_is_name_8ec86330(mut a0: Arc<str>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut t_16: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_1 = Big::S(64i64);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = k_std_str_char_len_96e96389(a0.clone());
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_blocks_is_name_8ec86330_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_17 = k_std_str_all_chars_2cab6ee1_u(a0, t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
} else {
r_18 = 0u8;
}
r_19 = r_18;
} else {
r_19 = 0u8;
}
return r_19;
}

pub fn k_strata_kernel_blocks_is_name_8ec86330_l_9(mut a0: u32) -> u8 {
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_capabilities_declaration_p_9ea03c70_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut v_1: Tstd_Map_d4f4b733 = Tstd_Map_d4f4b733::__nm_zero();
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstd_Tuple2_50e573b2>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Tstd_Tuple2_50e573b2 = Tstd_Tuple2_50e573b2::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_20: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut x_23: Arc<str> = Arc::<str>::from("");
let mut x_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_26: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut r_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: u8 = 0u8;
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_14.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_036c948e::C0 => {
r_44 = a1;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
v_1 = __f0.clone();
x_2 = k_std_map_size_130262b0(v_1.clone());
t_3 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_4 = __nm_blt(t_3, x_2.clone());
if (t_4) != 0 {
t_5 = __nm_bdec(x_2);
t_6 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(" capabilities is more than the maximum of ")));
t_8 = k_strata_kernel_limits_MAX_CAPABILITIES_0b0ce2a3(0u8);
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(&*(t_7), &*(t_9));
r_11 = { let mut __t = a1; let __v = t_10; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_11 = a1;
}
x_12 = r_11;
t_13 = k_std_map_entries_8f7f0b54(v_1);
t_14 = x_12;
t_16 = 0u64;
t_17 = (t_13.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.capabilities.declaration_problems");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_13[__nm_ix(t_16)].clone();
t_19 = t_15.f_1.clone();
t_20 = t_15.f_0.clone();
x_21 = t_20.f_0.clone();
t_22 = t_19.f_0.clone();
x_23 = t_22.f_0.clone();
x_24 = __nm_cat(&*(Arc::<str>::from("capability ")), &*(x_23.clone()));
t_25 = t_15.f_0.clone();
t_26 = t_19.f_0.clone();
t_27 = k_strata_types_CapabilityName_eq_6c4686b9_u(t_25, t_26);
t_28 = ((t_27) ^ (1u8));
if (t_28) != 0 {
t_29 = __nm_cat(&*(x_24.clone()), &*(Arc::<str>::from(": held under the key ")));
t_30 = __nm_cat(&*(t_29), &*(x_21));
r_31 = { let mut __t = t_14; let __v = t_30; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_31 = t_14;
}
x_32 = r_31;
t_33 = k_strata_kernel_capabilities_well_formed_6bff3368(x_23);
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
t_35 = __nm_cat(&*(x_24.clone()), &*(Arc::<str>::from(": an id is a namespace and a name of lower-case letters, digits and underscores, joined by two underscores")));
r_36 = { let mut __t = x_32; let __v = t_35; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_36 = x_32;
}
x_37 = r_36;
t_38 = t_19.f_1.clone();
t_39 = k_std_str_trim_f3b21b62(t_38);
t_40 = __nm_seq(&*(t_39), &*(Arc::<str>::from("")));
if (t_40) != 0 {
t_41 = __nm_cat(&*(x_24), &*(Arc::<str>::from(": a capability needs a name")));
r_42 = { let mut __t = x_37; let __v = t_41; __nm_push("strata.kernel.capabilities.declaration_problems", &mut __t, __v); __t };
} else {
r_42 = x_37;
}
x_43 = r_42;
t_14 = x_43;
t_16 = (t_16).wrapping_add(1u64);
}
r_44 = t_14;
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

pub fn k_strata_kernel_computed_store_9b29c6db_u(mut a0: Tstrata_types_Record, mut a1: Tstd_Map_53439446) -> Tstrata_types_Record {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_15: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_entries_53c3aff2(a1);
t_1 = a0;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.computed.store");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = t_2.f_1.clone();
t_7 = k_strata_kernel_types_Value_is_null_1f043704(t_6);
if (t_7) != 0 {
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = t_1.f_6.clone();
t_10 = t_2.f_0.clone();
r_15 = k_std_map_remove_2e3a8cee_u(t_8, t_9, t_10);
} else {
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = t_1.f_6.clone();
t_13 = t_2.f_0.clone();
t_14 = t_2.f_1.clone();
r_15 = k_std_map_insert_a112722b_u(t_11, t_12, t_13, t_14);
}
t_1 = Tstrata_types_Record { f_6: r_15, ..t_1 };
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_computed_values_d7eb0ede_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Principal, mut a4: Tstd_Set_a4e5261e, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_9baf6166 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_3: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_4: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_5: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_6: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_8: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_9: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_10: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut t_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut v_15: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_23: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_24: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_25: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_53: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut r_54: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_56: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a2)) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_3 = k_std_map_empty_a5915e25();
t_4 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_5 = Tstrata_kernel_expr_Env { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: a5, f_5: a3, f_6: a4, f_7: t_4 };
t_6 = a1.f_2.clone();
t_7 = k_std_map_values_e3472a93(t_6);
t_8 = k_std_map_empty_4af37d18();
t_9 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_8)) };
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_7.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.computed.values");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_7[__nm_ix(t_12)].clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_15 = __f0.clone();
t_16 = t_11.f_9.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_54 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(v_15)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_expr_eval_1a19cd7b_u(v_17.clone(), x_5.clone());
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_19 = __f0.clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_21 = t_11.f_0.clone();
t_22 = k_std_map_insert_a112722b_u(t_20, v_15, t_21, v_19);
r_53 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C0(t_22)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_rules_missing_error_4c4b271b_u(v_17.clone(), x_5.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_25 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_26 = a1.f_0.clone();
t_27 = t_26.f_0.clone();
t_28 = t_11.f_0.clone();
t_29 = t_28.f_0.clone();
t_30 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_23.clone());
t_31 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_30));
t_32 = __nm_cat(&*(t_29), &*(t_31));
t_33 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_32));
t_34 = __nm_cat(&*(t_27), &*(t_33));
t_35 = __nm_cat(&*(Arc::<str>::from("computed ")), &*(t_34));
t_36 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, t_35);
t_37 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_38 = a1.f_0.clone();
t_39 = t_38.f_0.clone();
t_40 = t_11.f_0.clone();
t_41 = t_40.f_0.clone();
t_42 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_41));
t_43 = __nm_cat(&*(t_39), &*(t_42));
t_44 = __nm_cat(&*(Arc::<str>::from("computed:")), &*(t_43));
t_45 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(v_17);
t_46 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_23);
t_47 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_46));
t_48 = __nm_cat(&*(t_45), &*(t_47));
t_49 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_44, t_48);
t_50 = { let mut __t = t_37; let __v = t_49; __nm_push("strata.kernel.computed.values", &mut __t, __v); __t };
r_52 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_36, t_50);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_51 = __f0.clone();
r_52 = v_51;
}
_ => {
__nm_trap();
}
}
}
r_53 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(r_52)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_55 = __f0.clone();
r_56 = Tstrata_types_Result_9baf6166 { v: Arc::new(__nm_Tstrata_types_Result_9baf6166::C1(v_55)) };
}
_ => {
__nm_trap();
}
}
}
t_10 = r_56;
t_12 = (t_12).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_duties_problems_53753172_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut v_1: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Big = Big::default();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Tstd_Tuple2_88be949b = Tstd_Tuple2_88be949b::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_22: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_23: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8> = (Arc::new(|_p0: Tstrata_kernel_duties_Separation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>);
let mut t_40: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_41: u8 = 0u8;
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut r_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_49: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut r_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: u8 = 0u8;
let mut t_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_66: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut r_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: u8 = 0u8;
let mut t_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_93: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut r_97: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_98: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_99: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: u8 = 0u8;
let mut t_103: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_104: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: u8 = 0u8;
let mut t_111: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: u8 = 0u8;
let mut t_114: u8 = 0u8;
let mut t_115: u8 = 0u8;
let mut t_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_117: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut r_125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: u8 = 0u8;
let mut t_130: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut r_135: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_142: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_24.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
r_142 = a1;
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(0u8);
t_3 = k_std_map_size_5f135411(v_1.clone());
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
t_5 = Arc::new(Vec::<Arc<str>>::new());
t_6 = k_std_map_size_5f135411(v_1.clone());
t_7 = __nm_bdec(t_6);
t_8 = k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(0u8);
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(&*(Arc::<str>::from(" separations is more than the maximum of ")), &*(t_9));
t_11 = __nm_cat(&*(t_7), &*(t_10));
t_12 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_11));
r_13 = { let mut __t = t_5; let __v = t_12; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_13 = Arc::new(Vec::<Arc<str>>::new());
}
t_14 = k_std_map_entries_a313cfc4(v_1);
t_15 = Arc::new(Vec::<Arc<str>>::new());
t_16 = t_15;
t_18 = 0u64;
t_19 = (t_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.duties.problems");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_14[__nm_ix(t_18)].clone();
t_21 = t_17.f_1.clone();
t_22 = t_17.f_0.clone();
t_23 = t_21.f_0.clone();
t_24 = k_strata_types_SeparationId_eq_c67f834d_u(t_22, t_23);
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
t_26 = Arc::new(Vec::<Arc<str>>::new());
t_27 = t_17.f_0.clone();
t_28 = t_27.f_0.clone();
t_29 = __nm_cat(&*(Arc::<str>::from("separation ")), &*(t_28));
t_30 = t_21.f_0.clone();
t_31 = t_30.f_0.clone();
t_32 = __nm_cat(&*(Arc::<str>::from(": the key is not the id ")), &*(t_31));
t_33 = __nm_cat(&*(t_29), &*(t_32));
r_34 = { let mut __t = t_26; let __v = t_33; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_34 = Arc::new(Vec::<Arc<str>>::new());
}
t_39 = { let __c0 = t_17.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> u8 { k_strata_kernel_duties_problems_53753172_u_l_35(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>) };
t_40 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_41 = k_std_array_any_59c014e0_u(t_39, t_40);
if (t_41) != 0 {
t_42 = Arc::new(Vec::<Arc<str>>::new());
t_43 = t_17.f_0.clone();
t_44 = t_43.f_0.clone();
t_45 = __nm_cat(&*(Arc::<str>::from("separation ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(": the id is a separation of the platform")));
r_47 = { let mut __t = t_42; let __v = t_46; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_47 = Arc::new(Vec::<Arc<str>>::new());
}
t_48 = t_21.f_1.clone();
t_49 = t_21.f_3.clone();
t_50 = k_strata_types_CapabilityName_eq_6c4686b9_u(t_48, t_49);
if (t_50) != 0 {
t_51 = Arc::new(Vec::<Arc<str>>::new());
t_52 = t_17.f_0.clone();
t_53 = t_52.f_0.clone();
t_54 = __nm_cat(&*(Arc::<str>::from("separation ")), &*(t_53));
t_55 = t_21.f_1.clone();
t_56 = t_55.f_0.clone();
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(" twice")));
t_58 = __nm_cat(&*(Arc::<str>::from(": it names the capability ")), &*(t_57));
t_59 = __nm_cat(&*(t_54), &*(t_58));
r_60 = { let mut __t = t_51; let __v = t_59; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_60 = Arc::new(Vec::<Arc<str>>::new());
}
t_61 = t_21.f_1.clone();
t_62 = t_61.f_0.clone();
t_63 = k_std_str_trim_f3b21b62(t_62);
t_64 = k_std_eq_str_3d2bf7a2_u(t_63, Arc::<str>::from(""));
if (t_64) != 0 {
t_65 = Arc::new(Vec::<Arc<str>>::new());
t_66 = t_17.f_0.clone();
t_67 = t_66.f_0.clone();
t_68 = __nm_cat(&*(Arc::<str>::from("separation ")), &*(t_67));
t_69 = __nm_cat(&*(t_68), &*(Arc::<str>::from(": the left capability needs a name")));
r_88 = { let mut __t = t_65; let __v = t_69; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
t_70 = t_21.f_1.clone();
t_71 = t_70.f_0.clone();
t_72 = k_strata_kernel_capabilities_is_product_fo_509ee255(t_71);
t_73 = t_21.f_1.clone();
t_74 = t_73.f_0.clone();
t_75 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0.clone(), t_74);
t_76 = ((t_75) ^ (1u8));
t_77 = ((t_72) & (t_76));
if (t_77) != 0 {
t_78 = Arc::new(Vec::<Arc<str>>::new());
t_79 = t_17.f_0.clone();
t_80 = t_79.f_0.clone();
t_81 = __nm_cat(&*(Arc::<str>::from("separation ")), &*(t_80));
t_82 = t_21.f_1.clone();
t_83 = t_82.f_0.clone();
t_84 = __nm_cat(&*(t_83), &*(Arc::<str>::from(" is neither a platform capability nor declared in the tenant")));
t_85 = __nm_cat(&*(Arc::<str>::from(": capability ")), &*(t_84));
t_86 = __nm_cat(&*(t_81), &*(t_85));
r_87 = { let mut __t = t_78; let __v = t_86; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_87 = Arc::new(Vec::<Arc<str>>::new());
}
r_88 = r_87;
}
t_89 = t_21.f_2.clone();
t_90 = k_std_str_trim_f3b21b62(t_89);
t_91 = k_std_eq_str_3d2bf7a2_u(t_90, Arc::<str>::from(""));
if (t_91) != 0 {
t_92 = Arc::new(Vec::<Arc<str>>::new());
t_93 = t_17.f_0.clone();
t_94 = t_93.f_0.clone();
t_95 = __nm_cat(&*(Arc::<str>::from("separation ")), &*(t_94));
t_96 = __nm_cat(&*(t_95), &*(Arc::<str>::from(": the left duty needs a sentence")));
r_97 = { let mut __t = t_92; let __v = t_96; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_97 = Arc::new(Vec::<Arc<str>>::new());
}
t_98 = k_std_array_concat_2da9cacc_u(r_88, r_97);
t_99 = t_21.f_3.clone();
t_100 = t_99.f_0.clone();
t_101 = k_std_str_trim_f3b21b62(t_100);
t_102 = k_std_eq_str_3d2bf7a2_u(t_101, Arc::<str>::from(""));
if (t_102) != 0 {
t_103 = Arc::new(Vec::<Arc<str>>::new());
t_104 = t_17.f_0.clone();
t_105 = t_104.f_0.clone();
t_106 = __nm_cat(&*(Arc::<str>::from("separation ")), &*(t_105));
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(": the right capability needs a name")));
r_126 = { let mut __t = t_103; let __v = t_107; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
t_108 = t_21.f_3.clone();
t_109 = t_108.f_0.clone();
t_110 = k_strata_kernel_capabilities_is_product_fo_509ee255(t_109);
t_111 = t_21.f_3.clone();
t_112 = t_111.f_0.clone();
t_113 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0.clone(), t_112);
t_114 = ((t_113) ^ (1u8));
t_115 = ((t_110) & (t_114));
if (t_115) != 0 {
t_116 = Arc::new(Vec::<Arc<str>>::new());
t_117 = t_17.f_0.clone();
t_118 = t_117.f_0.clone();
t_119 = __nm_cat(&*(Arc::<str>::from("separation ")), &*(t_118));
t_120 = t_21.f_3.clone();
t_121 = t_120.f_0.clone();
t_122 = __nm_cat(&*(t_121), &*(Arc::<str>::from(" is neither a platform capability nor declared in the tenant")));
t_123 = __nm_cat(&*(Arc::<str>::from(": capability ")), &*(t_122));
t_124 = __nm_cat(&*(t_119), &*(t_123));
r_125 = { let mut __t = t_116; let __v = t_124; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_125 = Arc::new(Vec::<Arc<str>>::new());
}
r_126 = r_125;
}
t_127 = t_21.f_4.clone();
t_128 = k_std_str_trim_f3b21b62(t_127);
t_129 = k_std_eq_str_3d2bf7a2_u(t_128, Arc::<str>::from(""));
if (t_129) != 0 {
t_130 = Arc::new(Vec::<Arc<str>>::new());
t_131 = t_17.f_0.clone();
t_132 = t_131.f_0.clone();
t_133 = __nm_cat(&*(Arc::<str>::from("separation ")), &*(t_132));
t_134 = __nm_cat(&*(t_133), &*(Arc::<str>::from(": the right duty needs a sentence")));
r_135 = { let mut __t = t_130; let __v = t_134; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_135 = Arc::new(Vec::<Arc<str>>::new());
}
t_136 = k_std_array_concat_2da9cacc_u(r_126, r_135);
t_137 = k_std_array_concat_2da9cacc_u(t_98, t_136);
t_138 = k_std_array_concat_2da9cacc_u(r_60, t_137);
t_139 = k_std_array_concat_2da9cacc_u(r_47, t_138);
t_140 = k_std_array_concat_2da9cacc_u(r_34, t_139);
t_16 = k_std_array_concat_2da9cacc_u(t_16, t_140);
t_18 = (t_18).wrapping_add(1u64);
}
t_141 = k_std_array_concat_2da9cacc_u(r_13, t_16);
r_142 = k_std_array_concat_2da9cacc_u(a1, t_141);
}
_ => {
__nm_trap();
}
}
}
return r_142;
}

pub fn k_strata_kernel_duties_problems_53753172_u_l_35(mut cp_37: Tstrata_types_SeparationId, mut a0: Tstrata_kernel_duties_Separation) -> u8 {
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
t_36 = a0.f_0.clone();
t_38 = cp_37.f_0.clone();
return k_std_eq_str_3d2bf7a2_u(t_36, t_38);
}

pub fn k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_kernel_dependencies_DependentId) -> Tstd_Map_e50d5185 {
let mut t_0: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_2: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
let mut v_3: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_8c5ecf16>> = Arc::new(Vec::new());
let mut t_5: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_6: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_7: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut x_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_18: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_19: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut r_22: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut r_23: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_d32902ca_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_23 = k_std_map_empty_464ab4f9();
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_std_map_entries_9d9193c6(v_3);
t_5 = k_std_map_empty_464ab4f9();
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.evolution.PinBook.behind");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
t_11 = t_7.f_0.clone();
x_12 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(a0.clone(), t_11);
t_13 = t_7.f_1.clone();
t_14 = (((t_13) < (x_12)) as u8);
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = k_std_Tuple2_cmp_04ec56b6(t_15);
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_18 = (&*(t_16))(t_17);
t_19 = t_7.f_0.clone();
t_20 = t_7.f_1.clone();
t_21 = Tstd_Tuple2_e9b2764b { f_0: t_20, f_1: x_12 };
r_22 = k_std_map_insert_9d624f97_u(t_18, t_6, t_19, t_21);
} else {
r_22 = t_6;
}
t_6 = r_22;
t_8 = (t_8).wrapping_add(1u64);
}
r_23 = t_6;
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_evolution_PinBook_version_df4e9c58_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstd_Tuple2_8f02d251) -> u64 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_04ec56b6(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_4 = a0.f_0.clone();
t_5 = Big::S(1i64);
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.PinBook.version", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_6 = ((__nm_btos(t_5)) as u64);
return k_std_map_get_or_71a43b17_u(t_3, t_4, a1, t_6);
}

pub fn k_strata_kernel_evolution_advance_82b40373_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Arc<Vec<Tstrata_kernel_dependencies_Assessment>>) -> Tstrata_kernel_evolution_PinBook {
let mut x_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut r_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_7: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Big = Big::default();
let mut x_13: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_14: Big = Big::default();
let mut x_15: Tstrata_kernel_dependencies_Assessment = Tstrata_kernel_dependencies_Assessment::__nm_zero();
let mut t_16: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut t_17: Tstrata_kernel_dependencies_ChangeClass = Tstrata_kernel_dependencies_ChangeClass::__nm_zero();
let mut r_18: u8 = 0u8;
let mut x_19: u8 = 0u8;
let mut t_20: Tstd_Set_bdc8c710 = Tstd_Set_bdc8c710::__nm_zero();
let mut t_21: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_22: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_23: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut x_27: u64 = 0u64;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_37: u8 = 0u8;
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_44: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_45: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_47: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_48: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_49: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_50: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_51: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_52: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_53: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_54: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_55: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_56: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_57: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_58: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_59: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_60: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_65: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_66: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_67: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_68: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_69: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_70: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_71: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_72: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: u8 = 0u8;
let mut v_87: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_88: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_89: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_90: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_91: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_92: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut v_94: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_95: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_109: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_114: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_115: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_116: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_117: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_118: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_119: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_120: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_121: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_122: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut v_123: Arc<str> = Arc::<str>::from("");
let mut v_124: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_125: Arc<str> = Arc::<str>::from("");
let mut v_126: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_127: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_128: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_129: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_130: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut x_131: Tstd_Map_f6f6da5f = Tstd_Map_f6f6da5f::__nm_zero();
let mut t_132: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_133: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_134: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_135: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_136: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_137: Big = Big::default();
let mut t_138: u64 = 0u64;
let mut t_139: u64 = 0u64;
let mut x_140: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_141: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut r_142: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut x_143: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_144: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_145: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_146: Tstrata_kernel_evolution_PinBook = Tstrata_kernel_evolution_PinBook::__nm_zero();
let mut t_147: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_148: u64 = 0u64;
let mut t_149: u64 = 0u64;
let mut t_151: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_152: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_153: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_blt(x_0.clone(), x_1.clone());
if (t_2) != 0 {
r_3 = x_0;
} else {
r_3 = x_1;
}
x_4 = r_3;
t_5 = Big::S(0i64);
t_6 = k_std_array_range_b5e8a0dd_u(t_5, x_4);
t_7 = a0;
t_9 = 0u64;
t_10 = (t_6.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.evolution.advance");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_6[__nm_ix(t_9)].clone();
t_12 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_13 = a1[__nm_ix(((__nm_btos(t_8.clone())) as u64))].clone();
t_14 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_8.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_15 = a2[__nm_ix(((__nm_btos(t_8)) as u64))].clone();
t_16 = x_15.f_0.clone();
t_17 = x_15.f_3.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_kernel_dependencies_ChangeClass::C0 => {
r_18 = 0u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C1 => {
r_18 = 0u8;
}
__nm_Tstrata_kernel_dependencies_ChangeClass::C2 => {
r_18 = 1u8;
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
if (x_19) != 0 {
t_20 = t_16.f_0.clone();
t_21 = k_std_set_elements_e635f88a(t_20);
t_22 = t_7;
t_24 = 0u64;
t_25 = (t_21.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.evolution.advance");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_21[__nm_ix(t_24)].clone();
x_27 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(t_22.clone(), t_23.clone());
{ let __nm_s = x_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
v_36 = __f4.clone();
v_37 = __f5.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_44 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_47 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_48 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_49 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_50 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_51 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_52 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_53 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_54 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_55 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_56 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_57 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_58 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_59 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_60 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_65 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_66 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_67 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_68 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_69 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_70 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_71 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_72 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_75 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_78 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_81 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_84 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_87 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_88 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_89 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_90 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_91 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_92 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_93 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_94 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_95 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_98 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_99 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
v_102 = __f2.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
v_105 = __f2.clone();
v_106 = __f3.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
v_109 = __f2.clone();
v_110 = __f3.clone();
v_111 = __f4.clone();
v_112 = __f5.clone();
t_113 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_114 = k_std_Tuple2_cmp_04ec56b6(t_113);
t_115 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_116 = (&*(t_114))(t_115);
t_117 = k_std_Tuple2_cmp_9a099497(t_116);
t_118 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_119 = (&*(t_117))(t_118);
t_120 = t_22.f_2.clone();
t_121 = Tstd_Tuple2_8c5ecf16 { f_0: t_23.clone(), f_1: x_27 };
t_122 = Tstrata_kernel_evolution_Projection { f_0: v_110, f_1: v_111, f_2: v_112 };
r_130 = k_std_map_insert_6436cdb0_u(t_119, t_120, t_121, t_122);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_123 = __f0.clone();
v_124 = __f1.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_125 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_126 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_127 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_128 = __f0.clone();
r_130 = t_22.f_2.clone();
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_129 = __f0.clone();
r_130 = t_22.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_133 = k_std_Tuple2_cmp_04ec56b6(t_132);
t_134 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_135 = (&*(t_133))(t_134);
t_136 = t_22.f_0.clone();
t_137 = Big::S(1i64);
if (((__nm_blt(t_137.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_137.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.advance", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_138 = ((__nm_btos(t_137)) as u64);
t_139 = (x_27).wrapping_add(t_138);
x_140 = k_std_map_insert_34d28360_u(t_135, t_136, t_23, t_139);
t_141 = t_22.f_1.clone();
t_22 = Tstrata_kernel_evolution_PinBook { f_0: x_140, f_1: t_141, f_2: x_131 };
t_24 = (t_24).wrapping_add(1u64);
}
r_142 = t_22;
} else {
r_142 = t_7;
}
x_143 = r_142;
t_144 = t_16.f_2.clone();
t_145 = k_std_set_elements_1e0e2f82(t_144);
t_146 = x_143;
t_148 = 0u64;
t_149 = (t_145.len() as u64);
'l_L_150: loop {
__nm_tick("strata.kernel.evolution.advance");
if ((((t_148) >= (t_149)) as u8)) != 0 {
break 'l_L_150;
} else {
}
t_147 = t_145[__nm_ix(t_148)].clone();
t_151 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_152 = t_146.f_1.clone();
t_153 = k_std_map_remove_0b98dd3d_u(t_151, t_152, t_147);
t_146 = Tstrata_kernel_evolution_PinBook { f_1: t_153, ..t_146 };
t_148 = (t_148).wrapping_add(1u64);
}
t_7 = t_146;
t_9 = (t_9).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_evolution_check_left_inver_db68cab7_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Expr, mut a2: Arc<Vec<Tstrata_types_Value>>, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_6525f067 {
let mut t_0: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_1: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: u8 = 0u8;
let mut v_7: u8 = 0u8;
let mut v_8: i64 = 0i64;
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: i64 = 0i64;
let mut v_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut t_14: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_15: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_16: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut r_33: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_40: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.evolution.check_left_inverse");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_6 = __f0.clone();
{ let __nm_s = t_2.clone();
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
r_40 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_14 = k_strata_kernel_evolution_recode_6acddfe3_u(a0.clone(), t_2.clone(), a3.clone());
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_15 = __f0.clone();
t_16 = k_strata_kernel_evolution_recode_6acddfe3_u(a1.clone(), v_15.clone(), a3.clone());
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_types_Value_eq_f48447d0_u(v_17.clone(), t_2.clone());
if (t_18) != 0 {
r_27 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_19 = k_strata_kernel_debug_types_Value_e585e563(t_2);
t_20 = __nm_cat(&*(Arc::<str>::from("decode does not undo encode: ")), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" encodes to ")));
t_22 = k_strata_kernel_debug_types_Value_e585e563(v_15);
t_23 = __nm_cat(&*(t_21), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(" and decodes to ")));
t_25 = k_strata_kernel_debug_types_Value_e585e563(v_17);
t_26 = __nm_cat(&*(t_24), &*(t_25));
r_27 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_26)) };
}
r_33 = r_27;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_28 = __f0.clone();
t_29 = k_strata_kernel_debug_types_Value_e585e563(v_15);
t_30 = __nm_cat(&*(Arc::<str>::from("decode of ")), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(": ")));
t_32 = __nm_cat(&*(t_31), &*(v_28));
r_33 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_32)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_33;
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_debug_types_Value_e585e563(t_2);
t_36 = __nm_cat(&*(Arc::<str>::from("encode of ")), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(": ")));
t_38 = __nm_cat(&*(t_37), &*(v_34));
r_39 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_39;
}
r_42 = r_40;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_41 = __f0.clone();
r_42 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_42;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u(mut a0: Tstrata_types_SchemaChange, mut a1: Tstrata_kernel_dependencies_Assessment, mut a2: Tstrata_kernel_evolution_PinBook, mut a3: Tstrata_types_Timestamp) -> Tstrata_kernel_evolution_Verdict {
let mut t_0: Tstrata_kernel_dependencies_Footprint = Tstrata_kernel_dependencies_Footprint::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_5: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_8: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut x_12: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_39: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_40: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut x_42: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_51: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_53: Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId> = (Arc::new(|_p0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>);
let mut t_54: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_55: u64 = 0u64;
let mut t_56: u64 = 0u64;
let mut t_58: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_60: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut t_65: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut v_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut r_74: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_75: Arc<str> = Arc::<str>::from("");
let mut r_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>);
let mut t_111: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_112: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_113: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_115: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_117: u64 = 0u64;
let mut t_118: u64 = 0u64;
let mut t_120: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_121: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: u64 = 0u64;
let mut t_124: u64 = 0u64;
let mut v_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut r_129: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_130: Arc<str> = Arc::<str>::from("");
let mut r_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut v_134: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_135: Arc<str> = Arc::<str>::from("");
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_137: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_140: Arc<str> = Arc::<str>::from("");
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_143: u8 = 0u8;
let mut v_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_145: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_147: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_149: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_150: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_151: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_152: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_153: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_154: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_155: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_156: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_157: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_158: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_159: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_160: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_161: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_162: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_163: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_164: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_165: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_166: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_167: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_168: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_169: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_170: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_171: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_172: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_173: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_174: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_175: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_176: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_177: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_178: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_180: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_181: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_182: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_183: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_185: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_186: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_187: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_188: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_189: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_190: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_192: u8 = 0u8;
let mut v_193: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_194: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_195: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_196: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_197: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_198: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_199: Arc<str> = Arc::<str>::from("");
let mut v_200: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_201: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_203: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_204: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_208: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_210: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_211: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_212: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_213: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_214: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_215: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_217: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_218: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut v_220: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_221: Arc<str> = Arc::<str>::from("");
let mut v_222: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_223: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_224: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_225: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_226: u8 = 0u8;
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Tstd_Set_af8caed9 = Tstd_Set_af8caed9::__nm_zero();
let mut t_229: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_231: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>);
let mut t_232: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_233: u64 = 0u64;
let mut t_234: u64 = 0u64;
let mut t_236: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_237: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: u64 = 0u64;
let mut t_240: u64 = 0u64;
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut r_245: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_246: Arc<str> = Arc::<str>::from("");
let mut r_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut r_251: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
let mut r_252: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
let mut r_253: Tstrata_kernel_evolution_Verdict = Tstrata_kernel_evolution_Verdict::__nm_zero();
t_0 = a1.f_0.clone();
t_4 = { let __c0 = a1.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_5 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u(a2.clone(), a3.clone());
t_7 = { (Arc::new(move |_a0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_6(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>) };
t_8 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(t_5[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
x_12 = k_std_array_filter_c2822460_u(t_4, t_8);
t_39 = { let __c0 = a2.f_1.clone(); let __c1 = a2.clone(); let __c2 = t_0.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_13(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_40 = a1.f_4.clone();
t_41 = k_std_set_elements_1e0e2f82(t_40);
x_42 = k_std_array_filter_c2822460_u(t_39, t_41);
t_43 = Big::S(0i64);
t_44 = __nm_bofu((((x_12.len() as u64)) as u128));
t_45 = __nm_blt(t_43, t_44);
if (t_45) != 0 {
t_46 = a1.f_2.clone();
t_50 = { let __c0 = a1.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_47(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_51 = k_strata_kernel_evolution_expired_pins_eeec7bb4_u(a2, a3);
t_53 = { (Arc::new(move |_a0: Tstd_Tuple2_866c813d| -> Tstrata_kernel_dependencies_DependentId { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_52(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId>) };
t_54 = Arc::new(Vec::<Tstrata_kernel_dependencies_DependentId>::new());
t_55 = 0u64;
t_56 = (t_51.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
{ let __v = (&*(t_53.clone()))(t_51[__nm_ix(t_55)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_54, __v); }
t_55 = (t_55).wrapping_add(1u64);
}
t_58 = k_std_array_filter_c2822460_u(t_50, t_54);
t_60 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_59(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_61 = Arc::new(Vec::<Arc<str>>::new());
t_62 = 0u64;
t_63 = (t_58.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
{ let __v = (&*(t_60.clone()))(t_58[__nm_ix(t_62)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_61, __v); }
t_62 = (t_62).wrapping_add(1u64);
}
t_65 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_66 = t_65;
t_68 = 0u64;
t_69 = (t_61.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_61[__nm_ix(t_68)].clone();
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_74 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_67)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_71 = __f0.clone();
t_72 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_67));
t_73 = __nm_cat(&*(v_71), &*(t_72));
r_74 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_73)) };
}
_ => {
__nm_trap();
}
}
}
t_66 = r_74;
t_68 = (t_68).wrapping_add(1u64);
}
{ let __nm_s = t_66;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_76 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_75 = __f0.clone();
r_76 = v_75;
}
_ => {
__nm_trap();
}
}
}
t_77 = __nm_cat(&*(r_76), &*(Arc::<str>::from(" is held past its deprecation window (MIG-598)")));
t_78 = __nm_cat(&*(Arc::<str>::from(": the pin of ")), &*(t_77));
t_79 = __nm_cat(&*(t_46), &*(t_78));
r_253 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_79)) };
} else {
t_80 = Big::S(0i64);
t_81 = __nm_bofu((((x_42.len() as u64)) as u128));
t_82 = __nm_blt(t_80, t_81);
if (t_82) != 0 {
t_83 = a1.f_2.clone();
t_110 = { let __c0 = a2.f_1.clone(); let __c1 = a2.clone(); let __c2 = t_0.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_84(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> u8>) };
t_111 = a1.f_4.clone();
t_112 = k_std_set_elements_1e0e2f82(t_111);
t_113 = k_std_array_filter_c2822460_u(t_110, t_112);
t_115 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_114(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_116 = Arc::new(Vec::<Arc<str>>::new());
t_117 = 0u64;
t_118 = (t_113.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
{ let __v = (&*(t_115.clone()))(t_113[__nm_ix(t_117)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_116, __v); }
t_117 = (t_117).wrapping_add(1u64);
}
t_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_121 = t_120;
t_123 = 0u64;
t_124 = (t_116.len() as u64);
'l_L_125: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_123) >= (t_124)) as u8)) != 0 {
break 'l_L_125;
} else {
}
t_122 = t_116[__nm_ix(t_123)].clone();
{ let __nm_s = t_121;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_122)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_126 = __f0.clone();
t_127 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_122));
t_128 = __nm_cat(&*(v_126), &*(t_127));
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_128)) };
}
_ => {
__nm_trap();
}
}
}
t_121 = r_129;
t_123 = (t_123).wrapping_add(1u64);
}
{ let __nm_s = t_121;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_131 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_130 = __f0.clone();
r_131 = v_130;
}
_ => {
__nm_trap();
}
}
}
t_132 = __nm_cat(&*(Arc::<str>::from(" is a breaking change that reaches ")), &*(r_131));
t_133 = __nm_cat(&*(t_83), &*(t_132));
r_252 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_133)) };
} else {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_134 = __f0.clone();
v_135 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_136 = __f0.clone();
v_137 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
v_140 = __f2.clone();
v_141 = __f3.clone();
v_142 = __f4.clone();
v_143 = __f5.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_146 = __f0.clone();
v_147 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_148 = __f0.clone();
v_149 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_150 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_153 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_154 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_155 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_156 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_157 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_158 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_159 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_160 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_161 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_162 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_163 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_164 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_165 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_166 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_169 = __f0.clone();
v_170 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_171 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_172 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_173 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_174 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_175 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_176 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_177 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_178 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_179 = __f0.clone();
v_180 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_181 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_184 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_185 = __f0.clone();
v_186 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_187 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_188 = __f0.clone();
v_189 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_190 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_191 = __f0.clone();
v_192 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_193 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_194 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_195 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_196 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_197 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_198 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_199 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_200 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_201 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_202 = __f0.clone();
v_203 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_204 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_205 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
v_208 = __f2.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_209 = __f0.clone();
v_210 = __f1.clone();
v_211 = __f2.clone();
v_212 = __f3.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_213 = __f0.clone();
v_214 = __f1.clone();
v_215 = __f2.clone();
v_216 = __f3.clone();
v_217 = __f4.clone();
v_218 = __f5.clone();
r_226 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_219 = __f0.clone();
v_220 = __f1.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_221 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_222 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_223 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_224 = __f0.clone();
r_226 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_225 = __f0.clone();
r_226 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_226) != 0 {
r_251 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C0) };
} else {
t_227 = a1.f_2.clone();
t_228 = a1.f_4.clone();
t_229 = k_std_set_elements_1e0e2f82(t_228);
t_231 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<str> { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_230(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<str>>) };
t_232 = Arc::new(Vec::<Arc<str>>::new());
t_233 = 0u64;
t_234 = (t_229.len() as u64);
'l_L_235: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_233) >= (t_234)) as u8)) != 0 {
break 'l_L_235;
} else {
}
{ let __v = (&*(t_231.clone()))(t_229[__nm_ix(t_233)].clone()); __nm_push("strata.kernel.evolution.decide_breaking", &mut t_232, __v); }
t_233 = (t_233).wrapping_add(1u64);
}
t_236 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_237 = t_236;
t_239 = 0u64;
t_240 = (t_232.len() as u64);
'l_L_241: loop {
__nm_tick("strata.kernel.evolution.decide_breaking");
if ((((t_239) >= (t_240)) as u8)) != 0 {
break 'l_L_241;
} else {
}
t_238 = t_232[__nm_ix(t_239)].clone();
{ let __nm_s = t_237;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_245 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_238)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_242 = __f0.clone();
t_243 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_238));
t_244 = __nm_cat(&*(v_242), &*(t_243));
r_245 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_244)) };
}
_ => {
__nm_trap();
}
}
}
t_237 = r_245;
t_239 = (t_239).wrapping_add(1u64);
}
{ let __nm_s = t_237;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_247 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_246 = __f0.clone();
r_247 = v_246;
}
_ => {
__nm_trap();
}
}
}
t_248 = __nm_cat(&*(r_247), &*(Arc::<str>::from(" end (MIG-599)")));
t_249 = __nm_cat(&*(Arc::<str>::from(" has no left inverse (MIG-557), so it is not projected and waits until the pins of ")), &*(t_248));
t_250 = __nm_cat(&*(t_227), &*(t_249));
r_251 = Tstrata_kernel_evolution_Verdict { v: Arc::new(__nm_Tstrata_kernel_evolution_Verdict::C1(t_250)) };
}
r_252 = r_251;
}
r_253 = r_252;
}
return r_253;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_1(mut cp_3: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
t_2 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_set_has_e18df56a_u(t_2, cp_3, a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_114(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_13(mut cp_15: Tstd_Map_3fb0a56e, mut cp_34: Tstrata_kernel_evolution_PinBook, mut cp_36: Tstd_Set_bdc8c710, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_14: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
let mut v_17: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_37: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut r_38: u8 = 0u8;
t_14 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_d32902ca_u(t_14, cp_15, a0);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_38 = 1u8;
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
v_17 = __f0.clone();
t_35 = { let __c0 = v_17; let __c1 = cp_34; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_18(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_37 = k_std_set_elements_e635f88a(cp_36);
r_38 = k_std_array_any_d95f9cce_u(t_35, t_37);
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_18(mut cp_23: Tstd_Map_59c400e5, mut cp_30: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_29: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
t_19 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_20 = k_std_Tuple2_cmp_04ec56b6(t_19);
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_22 = (&*(t_20))(t_21);
t_24 = k_std_map_has_e7f2ba0f_u(t_22, cp_23.clone(), a0.clone());
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_Tuple2_cmp_04ec56b6(t_25);
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_28 = (&*(t_26))(t_27);
t_29 = k_std_map_get_or_71a43b17_u(t_28, cp_23, a0.clone(), 0u64);
t_31 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_30, a0);
t_32 = (((t_29) == (t_31)) as u8);
t_33 = ((t_32) ^ (1u8));
return ((t_24) & (t_33));
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_230(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_47(mut cp_49: Tstd_Set_af8caed9, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_48: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
t_48 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
return k_std_set_has_e18df56a_u(t_48, cp_49, a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_52(mut a0: Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0.clone();
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_59(mut a0: Tstrata_kernel_dependencies_DependentId) -> Arc<str> {
return k_strata_kernel_dependencies_DependentId_d_e324a192(a0);
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_6(mut a0: Tstd_Tuple2_866c813d) -> Tstrata_kernel_dependencies_DependentId {
return a0.f_0.clone();
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_84(mut cp_86: Tstd_Map_3fb0a56e, mut cp_105: Tstrata_kernel_evolution_PinBook, mut cp_107: Tstd_Set_bdc8c710, mut a0: Tstrata_kernel_dependencies_DependentId) -> u8 {
let mut t_85: Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>);
let mut t_87: Tstd_Option_cc8b1a0a = Tstd_Option_cc8b1a0a::__nm_zero();
let mut v_88: Tstd_Map_59c400e5 = Tstd_Map_59c400e5::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>);
let mut t_108: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut r_109: u8 = 0u8;
t_85 = { (Arc::new(move |_a0: Tstrata_kernel_dependencies_DependentId| -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering> { k_strata_kernel_dependencies_DependentId_c_aa439cae(_a0) }) as Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Arc<dyn Fn(Tstrata_kernel_dependencies_DependentId) -> Tstd_Ordering>>) };
t_87 = k_std_map_get_d32902ca_u(t_85, cp_86, a0);
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_cc8b1a0a::C0 => {
r_109 = 1u8;
}
__nm_Tstd_Option_cc8b1a0a::C1(__f0) => {
v_88 = __f0.clone();
t_106 = { let __c0 = v_88; let __c1 = cp_105; (Arc::new(move |_a0: Tstd_Tuple2_8f02d251| -> u8 { k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_89(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> u8>) };
t_108 = k_std_set_elements_e635f88a(cp_107);
r_109 = k_std_array_any_d95f9cce_u(t_106, t_108);
}
_ => {
__nm_trap();
}
}
}
return r_109;
}

pub fn k_strata_kernel_evolution_decide_breaking_605bc9a0_u_l_89(mut cp_94: Tstd_Map_59c400e5, mut cp_101: Tstrata_kernel_evolution_PinBook, mut a0: Tstd_Tuple2_8f02d251) -> u8 {
let mut t_90: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_91: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_92: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_93: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_95: u8 = 0u8;
let mut t_96: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_98: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_99: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_100: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut t_103: u8 = 0u8;
let mut t_104: u8 = 0u8;
t_90 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_91 = k_std_Tuple2_cmp_04ec56b6(t_90);
t_92 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_93 = (&*(t_91))(t_92);
t_95 = k_std_map_has_e7f2ba0f_u(t_93, cp_94.clone(), a0.clone());
t_96 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_97 = k_std_Tuple2_cmp_04ec56b6(t_96);
t_98 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_99 = (&*(t_97))(t_98);
t_100 = k_std_map_get_or_71a43b17_u(t_99, cp_94, a0.clone(), 0u64);
t_102 = k_strata_kernel_evolution_PinBook_version_df4e9c58_u(cp_101, a0);
t_103 = (((t_100) == (t_102)) as u8);
t_104 = ((t_103) ^ (1u8));
return ((t_95) & (t_104));
}

pub fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u(mut a0: Tstrata_kernel_evolution_PinBook, mut a1: Tstrata_types_Timestamp) -> Arc<Vec<Tstd_Tuple2_866c813d>> {
let mut t_0: Tstd_Map_3fb0a56e = Tstd_Map_3fb0a56e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_4: Tstrata_kernel_dependencies_DependentId = Tstrata_kernel_dependencies_DependentId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Map_e50d5185 = Tstd_Map_e50d5185::__nm_zero();
let mut t_9: Arc<Vec<Tstd_Tuple2_d518395d>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
let mut t_11: Tstd_Tuple2_d518395d = Tstd_Tuple2_d518395d::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut t_36: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut t_37: u64 = 0u64;
let mut t_38: Big = Big::default();
let mut t_39: u64 = 0u64;
let mut t_40: Big = Big::default();
let mut t_41: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_42: u8 = 0u8;
let mut t_43: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_44: Tstd_Tuple2_866c813d = Tstd_Tuple2_866c813d::__nm_zero();
let mut r_45: Arc<Vec<Tstd_Tuple2_866c813d>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_keys_6a130b9c(t_0);
t_2 = Arc::new(Vec::<Tstd_Tuple2_866c813d>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.evolution.expired_pins");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_evolution_PinBook_behind_999bc9a3_u(a0.clone(), t_4.clone());
t_9 = k_std_map_entries_ef1a3783(t_8);
t_10 = t_3;
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.evolution.expired_pins");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = t_11.f_1.clone();
t_36 = { let __c0 = a0.f_2.clone(); let __c1 = t_11.f_0.clone(); let __c2 = a1.f_0.clone(); (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_evolution_expired_pins_eeec7bb4_u_l_16(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
t_37 = t_15.f_0.clone();
t_38 = __nm_bofu(((t_37) as u128));
t_39 = t_15.f_1.clone();
t_40 = __nm_bofu(((t_39) as u128));
t_41 = k_std_array_range_b5e8a0dd_u(t_38, t_40);
t_42 = k_std_array_any_c5927897_u(t_36, t_41);
if (t_42) != 0 {
t_43 = t_11.f_0.clone();
t_44 = Tstd_Tuple2_866c813d { f_0: t_4.clone(), f_1: t_43 };
r_45 = { let mut __t = t_10; let __v = t_44; __nm_push("strata.kernel.evolution.expired_pins", &mut __t, __v); __t };
} else {
r_45 = t_10;
}
t_10 = r_45;
t_12 = (t_12).wrapping_add(1u64);
}
t_3 = t_10;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_evolution_expired_pins_eeec7bb4_u_l_16(mut cp_24: Tstd_Map_f6f6da5f, mut cp_25: Tstd_Tuple2_8f02d251, mut cp_33: i64, mut a0: Big) -> u8 {
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>>);
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8f02d251| -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Arc<dyn Fn(Tstd_Tuple2_8f02d251) -> Tstd_Ordering>>);
let mut t_21: Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>>);
let mut t_22: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>);
let mut t_23: Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8c5ecf16| -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Arc<dyn Fn(Tstd_Tuple2_8c5ecf16) -> Tstd_Ordering>>);
let mut t_26: u64 = 0u64;
let mut t_27: Tstd_Tuple2_8c5ecf16 = Tstd_Tuple2_8c5ecf16::__nm_zero();
let mut t_28: Tstd_Option_598fb299 = Tstd_Option_598fb299::__nm_zero();
let mut v_29: Tstrata_kernel_evolution_Projection = Tstrata_kernel_evolution_Projection::__nm_zero();
let mut t_30: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_31: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_32: i64 = 0i64;
let mut r_34: u8 = 0u8;
let mut r_35: u8 = 0u8;
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = k_std_Tuple2_cmp_04ec56b6(t_17);
t_19 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_20 = (&*(t_18))(t_19);
t_21 = k_std_Tuple2_cmp_9a099497(t_20);
t_22 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstd_Ordering> { k_std_cmp_u64_e16f91d7(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstd_Ordering>>) };
t_23 = (&*(t_21))(t_22);
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), a0.clone())))) != 0 {
__nm_fail("strata.kernel.evolution.expired_pins", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_26 = ((__nm_btos(a0)) as u64);
t_27 = Tstd_Tuple2_8c5ecf16 { f_0: cp_25, f_1: t_26 };
t_28 = k_std_map_get_c5c3c554_u(t_23, cp_24, t_27);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_598fb299::C0 => {
r_35 = 0u8;
}
__nm_Tstd_Option_598fb299::C1(__f0) => {
v_29 = __f0.clone();
t_30 = v_29.f_2.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_0.clone();
r_34 = (((t_32) <= (cp_33)) as u8);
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
return r_35;
}

pub fn k_strata_kernel_evolution_recode_6acddfe3_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Value, mut a2: Tstrata_types_Timestamp) -> Tstrata_types_Result_fb6d630f {
let mut t_0: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_5: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_8: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_10: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_11: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_12: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_13: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_14: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_15: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_16: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_17: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut x_18: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_20: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_23: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_26: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut r_28: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(Arc::<str>::from("value"));
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(Arc::<str>::from("recode"));
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_3 = __f0.clone();
t_4 = Tstrata_types_RecordId { f_0: 0u64 };
t_5 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = k_std_map_empty_4af37d18();
t_8 = k_std_map_insert_a112722b_u(t_6, t_7, v_1, a1);
x_9 = Tstrata_types_Record { f_0: t_4, f_1: v_3, f_2: 1u64, f_3: t_5, f_4: a2.clone(), f_5: a2.clone(), f_6: t_8 };
t_10 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(x_9)) };
t_11 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_12 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_13 = k_std_map_empty_a5915e25();
t_14 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_15 = k_std_set_empty_1c7e9b02();
t_16 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
x_17 = Tstrata_kernel_expr_Env { f_0: t_10, f_1: t_11, f_2: t_12, f_3: t_13, f_4: a2, f_5: t_14, f_6: t_15, f_7: t_16 };
x_18 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, x_17);
{ let __nm_s = x_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_19 = __f0.clone();
r_22 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(v_19)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_model_core_tenant_rule_lan_b91a9241(v_20);
r_22 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_22;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_23);
r_25 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_24)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_25;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_26 = __f0.clone();
t_27 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_26);
r_28 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_27)) };
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_holds_condition_params_85a46f77_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_HoldTarget) -> Tstd_Set_284063f7 {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_1: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_2: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_5: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>>);
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut r_14: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_15: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_32: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_0 = __f0.clone();
t_1 = a0.f_12.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_15 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_2 = __f0.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_086d788b_u(t_3, v_2, v_0);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
r_14 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = v_5.f_2.clone();
t_9 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<str> { k_strata_kernel_holds_condition_params_85a46f77_u_l_8(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>>) };
t_10 = Arc::new(Vec::<Arc<str>>::new());
t_11 = 0u64;
t_12 = (t_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.holds.condition_params");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_7[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.holds.condition_params", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
r_14 = k_std_set_of_array_7ceb5b19_u(t_6, t_10);
}
_ => {
__nm_trap();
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
r_32 = r_15;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_16 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = Arc::new(Vec::<Arc<str>>::new());
t_19 = { let mut __t = t_18; let __v = Arc::<str>::from("principal"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = Arc::<str>::from("team"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = Arc::<str>::from("role"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_22 = { let mut __t = t_21; let __v = Arc::<str>::from("action"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_23 = { let mut __t = t_22; let __v = Arc::<str>::from("invitation"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_24 = { let mut __t = t_23; let __v = Arc::<str>::from("address"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
r_32 = k_std_set_of_array_7ceb5b19_u(t_17, t_24);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = Arc::new(Vec::<Arc<str>>::new());
t_28 = { let mut __t = t_27; let __v = Arc::<str>::from("setting"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_29 = { let mut __t = t_28; let __v = Arc::<str>::from("level"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_30 = { let mut __t = t_29; let __v = Arc::<str>::from("team"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_31 = { let mut __t = t_30; let __v = Arc::<str>::from("value"); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
r_32 = k_std_set_of_array_7ceb5b19_u(t_26, t_31);
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_kernel_holds_condition_params_85a46f77_u_l_8(mut a0: Tstrata_types_TenantOperationInput) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_holds_problems_9f278cba_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut v_1: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_21: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut x_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_25: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut r_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut r_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_44: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_45: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_47: u8 = 0u8;
let mut v_48: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_50: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut v_51: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_52: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_53: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_54: u8 = 0u8;
let mut r_55: u8 = 0u8;
let mut x_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut r_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_65: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut r_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_73: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Big = Big::default();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut r_85: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_87: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut x_88: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_90: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_91: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut x_92: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_93: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_94: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_95: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_96: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_97: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_22.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_97 = a1;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(0u8);
t_3 = k_std_map_size_859c9dce(v_1.clone());
t_4 = __nm_blt(t_2, t_3);
if (t_4) != 0 {
t_5 = k_std_map_size_859c9dce(v_1.clone());
t_6 = __nm_bdec(t_5);
t_7 = k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(0u8);
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(&*(Arc::<str>::from(" hold rules is more than the maximum of ")), &*(t_8));
t_10 = __nm_cat(&*(t_6), &*(t_9));
t_11 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_10));
r_12 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_12 = a1;
}
x_13 = r_12;
t_14 = k_std_map_entries_2fe3e1f8(v_1);
t_15 = x_13;
t_17 = 0u64;
t_18 = (t_14.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.holds.problems");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_14[__nm_ix(t_17)].clone();
t_20 = t_16.f_1.clone();
t_21 = t_16.f_0.clone();
t_22 = t_21.f_0.clone();
x_23 = __nm_cat(&*(Arc::<str>::from("hold rule ")), &*(t_22));
t_24 = t_16.f_0.clone();
t_25 = t_20.f_0.clone();
t_26 = k_strata_types_HoldRuleId_eq_56e07f29_u(t_24, t_25);
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
t_28 = t_20.f_0.clone();
t_29 = t_28.f_0.clone();
t_30 = __nm_cat(&*(Arc::<str>::from(": the key is not the id ")), &*(t_29));
t_31 = __nm_cat(&*(x_23.clone()), &*(t_30));
r_32 = { let mut __t = t_15; let __v = t_31; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_32 = t_15;
}
x_33 = r_32;
t_34 = t_20.f_1.clone();
t_35 = k_std_str_trim_f3b21b62(t_34);
t_36 = __nm_bofu(((__nm_sblen(&*(t_35))) as u128));
t_37 = Big::S(0i64);
t_38 = __nm_beq(t_36, t_37);
if (t_38) != 0 {
t_39 = __nm_cat(&*(x_23.clone()), &*(Arc::<str>::from(": a hold rule needs a label")));
r_40 = { let mut __t = x_33; let __v = t_39; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_40 = x_33;
}
x_41 = r_40;
t_42 = t_20.f_2.clone();
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_43 = __f0.clone();
t_44 = a0.f_12.clone();
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_47 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_45 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_47 = k_std_map_has_62d58222_u(t_46, v_45, v_43);
}
_ => {
__nm_trap();
}
}
}
r_55 = r_47;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_50 = a0.f_2.clone();
r_55 = k_std_map_has_17017063_u(t_49, t_50, v_48);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_settings_definition_4873b07d_u(a0.clone(), v_51);
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
r_54 = 0u8;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_53 = __f0.clone();
r_54 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_54;
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
t_57 = ((x_56) ^ (1u8));
if (t_57) != 0 {
t_58 = t_20.f_2.clone();
t_59 = k_strata_kernel_debug_types_HoldTarget_02a345d1(t_58);
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from(" does not exist")));
t_61 = __nm_cat(&*(Arc::<str>::from(": its target ")), &*(t_60));
t_62 = __nm_cat(&*(x_23.clone()), &*(t_61));
r_63 = { let mut __t = x_41; let __v = t_62; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_63 = x_41;
}
x_64 = r_63;
t_65 = t_20.f_4.clone();
t_66 = t_65.f_0.clone();
t_67 = k_strata_kernel_holds_approver_problem_c6c0a820_u(a0.clone(), t_66);
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_71 = x_64;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_68 = __f0.clone();
t_69 = __nm_cat(&*(Arc::<str>::from(": ")), &*(v_68));
t_70 = __nm_cat(&*(x_23.clone()), &*(t_69));
r_71 = { let mut __t = x_64; let __v = t_70; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
t_73 = t_20.f_3.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_96 = x_72;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_74 = __f0.clone();
x_75 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_74.clone());
t_76 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_77 = __nm_blt(t_76, x_75.clone());
if (t_77) != 0 {
t_78 = __nm_bdec(x_75);
t_79 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_80 = __nm_bdec(t_79);
t_81 = __nm_cat(&*(Arc::<str>::from(" nodes, more than the maximum of ")), &*(t_80));
t_82 = __nm_cat(&*(t_78), &*(t_81));
t_83 = __nm_cat(&*(Arc::<str>::from(": its condition has ")), &*(t_82));
t_84 = __nm_cat(&*(x_23.clone()), &*(t_83));
r_85 = { let mut __t = x_72; let __v = t_84; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_85 = x_72;
}
x_86 = r_85;
t_87 = t_20.f_2.clone();
x_88 = k_strata_kernel_holds_condition_params_85a46f77_u(a0.clone(), t_87);
t_89 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_90 = a0.f_2.clone();
t_91 = k_std_map_keys_ba6a3fde(t_90);
x_92 = k_std_set_of_array_d69bd383_u(t_89, t_91);
t_93 = k_std_map_empty_709d5aea();
t_94 = a0.f_1.clone();
x_95 = Tstrata_kernel_expr_TypeEnv { f_0: t_93, f_1: x_88, f_2: x_92, f_3: t_94 };
r_96 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_86, x_23, Arc::<str>::from("condition"), v_74, x_95, 1u8);
}
_ => {
__nm_trap();
}
}
}
t_15 = r_96;
t_17 = (t_17).wrapping_add(1u64);
}
r_97 = t_15;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

pub fn k_strata_kernel_json_from_str_23ac16b2(mut a0: Arc<str>) -> Tstrata_types_Result_9fb7268b {
let mut t_0: Tstd_Result_84f52bec = Tstd_Result_84f52bec::__nm_zero();
let mut v_1: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_2: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_3: Tstd_json_Error = Tstd_json_Error::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
t_0 = k_std_json_parse_885eab89(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Result_84f52bec::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_json_of_std_287cb633(v_1);
r_5 = Tstrata_types_Result_9fb7268b { v: Arc::new(__nm_Tstrata_types_Result_9fb7268b::C0(t_2)) };
}
__nm_Tstd_Result_84f52bec::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_std_json_error_text_30cf8c79(v_3);
r_5 = Tstrata_types_Result_9fb7268b { v: Arc::new(__nm_Tstrata_types_Result_9fb7268b::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_json_of_std_287cb633(mut a0: Tstd_json_Value) -> Tstrata_types_Json {
let mut v_0: u8 = 0u8;
let mut v_1: Tstd_json_Number = Tstd_json_Number::__nm_zero();
let mut v_2: u64 = 0u64;
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Big = Big::default();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: i64 = 0i64;
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: f64 = 0.0f64;
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Arc<Vec<Tstd_json_Value>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstd_json_Value) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_json_Value| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_json_Value) -> Tstrata_types_Json>);
let mut t_17: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut v_21: Tstd_Map_17adf611 = Tstd_Map_17adf611::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple2_1fa7a4d5>> = Arc::new(Vec::new());
let mut t_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstd_Tuple2_1fa7a4d5 = Tstd_Tuple2_1fa7a4d5::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstd_json_Value = Tstd_json_Value::__nm_zero();
let mut t_32: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_json_Value::C0 => {
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_json_Value::C1(__f0) => {
v_0 = __f0.clone();
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstd_json_Value::C2(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstd_json_Number::C0(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
t_4 = __nm_bofu(((v_2) as u128));
t_5 = __nm_bdec(t_4);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_5)) };
}
__nm_Tstd_json_Number::C1(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
t_8 = __nm_bofs(((v_6) as i128));
t_9 = __nm_bdec(t_8);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_9)) };
}
__nm_Tstd_json_Number::C2(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
t_12 = k_std_json_f64_text_d68158e4(v_10);
r_13 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_13;
}
__nm_Tstd_json_Value::C3(__f0) => {
v_14 = __f0.clone();
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_14)) };
}
__nm_Tstd_json_Value::C4(__f0) => {
v_15 = __f0.clone();
t_16 = { (Arc::new(move |_a0: Tstd_json_Value| -> Tstrata_types_Json { k_strata_kernel_json_of_std_287cb633(_a0) }) as Arc<dyn Fn(Tstd_json_Value) -> Tstrata_types_Json>) };
t_17 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_18 = 0u64;
t_19 = (v_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.json.of_std");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
{ let __v = (&*(t_16.clone()))(v_15[__nm_ix(t_18)].clone()); __nm_push("strata.kernel.json.of_std", &mut t_17, __v); }
t_18 = (t_18).wrapping_add(1u64);
}
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_17)) };
}
__nm_Tstd_json_Value::C5(__f0) => {
v_21 = __f0.clone();
t_22 = k_std_map_entries_aac2429e(v_21);
t_23 = k_std_map_empty_0cbb3f3c();
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.json.of_std");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_30 = t_25.f_0.clone();
t_31 = t_25.f_1.clone();
t_32 = k_strata_kernel_json_of_std_287cb633(t_31);
t_24 = k_std_map_insert_a965dc39_u(t_29, t_24, t_30, t_32);
t_26 = (t_26).wrapping_add(1u64);
}
r_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_24)) };
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

pub fn k_strata_kernel_json_str_array_aed2592a_u(mut a0: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_types_Value>>) -> Arc<str> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.str.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.str.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return k_strata_kernel_json_str_join_b483ab00_u(t_0, Arc::<str>::from("["), Arc::<str>::from("]"));
}

pub fn k_strata_kernel_json_str_join_b483ab00_u(mut a0: Arc<Vec<Arc<str>>>, mut a1: Arc<str>, mut a2: Arc<str>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut r_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
t_0 = Arc::<str>::from("");
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.json.str.join");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = __nm_seq(&*(t_0.clone()), &*(Arc::<str>::from("")));
if (t_5) != 0 {
r_7 = t_1;
} else {
t_6 = __nm_cat(&*(t_0), &*(Arc::<str>::from(",")));
r_7 = __nm_cat(&*(t_6), &*(t_1));
}
t_0 = r_7;
t_2 = (t_2).wrapping_add(1u64);
}
x_8 = t_0;
t_9 = __nm_cat(&*(a1), &*(x_8));
return __nm_cat(&*(t_9), &*(a2));
}

pub fn k_strata_kernel_json_str_map_96923a8a_u(mut a0: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut a1: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>, mut a2: Tstd_Map_53439446) -> Arc<str> {
let mut t_0: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<str>> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<str>>);
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
t_0 = k_std_map_entries_53c3aff2(a2);
t_12 = { let __c0 = a0; let __c1 = a1; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> Arc<str> { k_strata_kernel_json_str_map_96923a8a_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> Arc<str>>) };
t_13 = Arc::new(Vec::<Arc<str>>::new());
t_14 = 0u64;
t_15 = (t_0.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.json.str.map");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
{ let __v = (&*(t_12.clone()))(t_0[__nm_ix(t_14)].clone()); __nm_push("strata.kernel.json.str.map", &mut t_13, __v); }
t_14 = (t_14).wrapping_add(1u64);
}
return k_strata_kernel_json_str_join_b483ab00_u(t_13, Arc::<str>::from("{"), Arc::<str>::from("}"));
}

pub fn k_strata_kernel_json_str_map_96923a8a_u_l_1(mut cp_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>, mut cp_9: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>, mut a0: Tstd_Tuple2_dbd99d95) -> Arc<str> {
let mut t_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
t_3 = a0.f_0.clone();
t_4 = (&*(cp_2))(t_3);
t_5 = k_strata_kernel_json_key_6b191010(t_4);
t_6 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_5)) };
t_7 = k_strata_kernel_json_text_9f83c7e0(t_6);
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(":")));
t_10 = a0.f_1.clone();
t_11 = (&*(cp_9))(t_10);
return __nm_cat(&*(t_8), &*(t_11));
}

pub fn k_strata_kernel_json_str_types_ObjectTypeI_9c4fc3ab(mut a0: Tstrata_types_ObjectTypeId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_633b9aef_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_PrincipalId_464e2c8e(mut a0: Tstrata_types_PrincipalId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_633b9aef_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_RecordId_d5579923(mut a0: Tstrata_types_RecordId) -> Arc<str> {
let mut t_0: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_1: u64 = 0u64;
t_0 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_557ae7ec_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_Record_07f4e56f(mut a0: Tstrata_types_Record) -> Arc<str> {
let mut x_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut x_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_10: u64 = 0u64;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut x_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>>);
let mut t_15: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut x_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut x_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut x_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>);
let mut t_28: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>);
let mut t_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut x_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = a0.f_0.clone();
t_2 = k_strata_kernel_json_str_types_RecordId_d5579923(t_1);
t_3 = __nm_cat(&*(Arc::<str>::from("\"id\":")), &*(t_2));
x_4 = { let mut __t = x_0; let __v = t_3; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_json_str_types_ObjectTypeI_9c4fc3ab(t_5);
t_7 = __nm_cat(&*(Arc::<str>::from("\"object\":")), &*(t_6));
x_8 = { let mut __t = x_4; let __v = t_7; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_9 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_via_557ae7ec_u(t_9, t_10);
t_12 = __nm_cat(&*(Arc::<str>::from("\"version\":")), &*(t_11));
x_13 = { let mut __t = x_8; let __v = t_12; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_14 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<str> { k_strata_kernel_json_str_types_PrincipalId_464e2c8e(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<str>>) };
t_15 = a0.f_3.clone();
t_16 = k_strata_kernel_json_str_option_d6342559_u(t_14, t_15);
t_17 = __nm_cat(&*(Arc::<str>::from("\"created_by\":")), &*(t_16));
x_18 = { let mut __t = x_13; let __v = t_17; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_19 = a0.f_4.clone();
t_20 = k_strata_kernel_json_str_types_Timestamp_321239bf(t_19);
t_21 = __nm_cat(&*(Arc::<str>::from("\"created_at\":")), &*(t_20));
x_22 = { let mut __t = x_18; let __v = t_21; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_23 = a0.f_5.clone();
t_24 = k_strata_kernel_json_str_types_Timestamp_321239bf(t_23);
t_25 = __nm_cat(&*(Arc::<str>::from("\"updated_at\":")), &*(t_24));
x_26 = { let mut __t = x_22; let __v = t_25; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
t_27 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstrata_types_Json { k_strata_kernel_json_types_FieldId_83f6a6f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstrata_types_Json>) };
t_28 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<str> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>) };
t_29 = a0.f_6.clone();
t_30 = k_strata_kernel_json_str_map_96923a8a_u(t_27, t_28, t_29);
t_31 = __nm_cat(&*(Arc::<str>::from("\"fields\":")), &*(t_30));
x_32 = { let mut __t = x_26; let __v = t_31; __nm_push("strata.kernel.json.str.types.Record", &mut __t, __v); __t };
return k_strata_kernel_json_str_join_b483ab00_u(x_32, Arc::<str>::from("{"), Arc::<str>::from("}"));
}

pub fn k_strata_kernel_json_str_types_Timestamp_321239bf(mut a0: Tstrata_types_Timestamp) -> Arc<str> {
let mut t_0: Arc<dyn Fn(i64) -> Tstrata_types_Json> = (Arc::new(|_p0: i64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>);
let mut t_1: i64 = 0i64;
t_0 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_1 = a0.f_0.clone();
return k_strata_kernel_json_str_via_a1ced0dd_u(t_0, t_1);
}

pub fn k_strata_kernel_json_str_types_Value_7f808bc4(mut a0: Tstrata_types_Value) -> Arc<str> {
let mut v_0: u8 = 0u8;
let mut t_1: Arc<dyn Fn(u8) -> Tstrata_types_Json> = (Arc::new(|_p0: u8| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: i64 = 0i64;
let mut t_5: Arc<dyn Fn(i64) -> Tstrata_types_Json> = (Arc::new(|_p0: i64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut v_12: i64 = 0i64;
let mut t_13: Arc<dyn Fn(i64) -> Tstrata_types_Json> = (Arc::new(|_p0: i64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_20: Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>);
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_23 = Arc::<str>::from("\"Null\"");
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: u8| -> Tstrata_types_Json { k_strata_kernel_json_bool_34b91b0e(_a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_str_via_eee8bc13_u(t_1, v_0);
t_3 = __nm_cat(&*(Arc::<str>::from("{\"Bool\":")), &*(t_2));
r_23 = __nm_cat(&*(t_3), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_str_via_a1ced0dd_u(t_5, v_4);
t_7 = __nm_cat(&*(Arc::<str>::from("{\"Int\":")), &*(t_6));
r_23 = __nm_cat(&*(t_7), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_8 = __f0.clone();
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_10 = k_strata_kernel_json_str_via_633b9aef_u(t_9, v_8);
t_11 = __nm_cat(&*(Arc::<str>::from("{\"Str\":")), &*(t_10));
r_23 = __nm_cat(&*(t_11), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: i64| -> Tstrata_types_Json { k_strata_kernel_json_i64_7274323c(_a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Json>) };
t_14 = k_strata_kernel_json_str_via_a1ced0dd_u(t_13, v_12);
t_15 = __nm_cat(&*(Arc::<str>::from("{\"Time\":")), &*(t_14));
r_23 = __nm_cat(&*(t_15), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_json_str_types_RecordId_d5579923(v_16);
t_18 = __nm_cat(&*(Arc::<str>::from("{\"Ref\":")), &*(t_17));
r_23 = __nm_cat(&*(t_18), &*(Arc::<str>::from("}")));
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_19 = __f0.clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<str> { k_strata_kernel_json_str_types_Value_7f808bc4(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<str>>) };
t_21 = k_strata_kernel_json_str_array_aed2592a_u(t_20, v_19);
t_22 = __nm_cat(&*(Arc::<str>::from("{\"List\":")), &*(t_21));
r_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from("}")));
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_json_str_via_557ae7ec_u(mut a0: Arc<dyn Fn(u64) -> Tstrata_types_Json>, mut a1: u64) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_633b9aef_u(mut a0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>, mut a1: Arc<str>) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_a1ced0dd_u(mut a0: Arc<dyn Fn(i64) -> Tstrata_types_Json>, mut a1: i64) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_json_str_via_eee8bc13_u(mut a0: Arc<dyn Fn(u8) -> Tstrata_types_Json>, mut a1: u8) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = (&*(a0))(a1);
return k_strata_kernel_json_text_9f83c7e0(t_0);
}

pub fn k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Big = Big::default();
let mut t_3: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Big = Big::default();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_21: Big = Big::default();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Big = Big::default();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut r_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_38: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_39: Big = Big::default();
let mut r_40: Big = Big::default();
let mut x_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Big = Big::default();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut r_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_53: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut t_59: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_60: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_61: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut r_68: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_70: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut v_71: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut t_72: u32 = 0u32;
let mut x_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: u8 = 0u8;
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut t_78: u8 = 0u8;
let mut t_79: u8 = 0u8;
let mut t_80: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Big = Big::default();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut r_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_91: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_93: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_94: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_97: u64 = 0u64;
let mut t_98: u64 = 0u64;
let mut t_100: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_101: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_102: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_103: u8 = 0u8;
let mut t_104: u8 = 0u8;
let mut t_105: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut r_109: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_110: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_111: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_112: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut x_113: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_114: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_116: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_117: u64 = 0u64;
let mut t_118: u64 = 0u64;
let mut r_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_120 = a1;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(0u8);
t_3 = v_1.f_0.clone();
t_4 = k_std_map_size_8631b0f4(t_3);
t_5 = __nm_blt(t_2, t_4);
if (t_5) != 0 {
t_6 = v_1.f_0.clone();
t_7 = k_std_map_size_8631b0f4(t_6);
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" ledger units is more than the maximum of ")));
t_11 = k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(0u8);
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(&*(t_10), &*(t_12));
r_14 = { let mut __t = a1; let __v = t_13; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_14 = a1;
}
x_15 = r_14;
t_16 = k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(0u8);
t_17 = v_1.f_1.clone();
t_18 = k_std_map_size_25989d45(t_17);
t_19 = __nm_blt(t_16, t_18);
if (t_19) != 0 {
t_20 = v_1.f_1.clone();
t_21 = k_std_map_size_25989d45(t_20);
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(" ledger pools is more than the maximum of ")));
t_25 = k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(0u8);
t_26 = __nm_bdec(t_25);
t_27 = __nm_cat(&*(t_24), &*(t_26));
r_28 = { let mut __t = x_15; let __v = t_27; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_28 = x_15;
}
x_29 = r_28;
t_30 = v_1.f_2.clone();
t_31 = Big::S(0i64);
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
t_37 = t_33.f_1.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_40 = t_32;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_38 = __f0.clone();
t_39 = Big::S(1i64);
r_40 = __nm_badd(t_32, t_39);
}
_ => {
__nm_trap();
}
}
}
t_32 = r_40;
t_34 = (t_34).wrapping_add(1u64);
}
x_41 = t_32;
t_42 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_43 = __nm_blt(t_42, x_41.clone());
if (t_43) != 0 {
t_44 = __nm_bdec(x_41);
t_45 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" ledger account limits is more than the maximum of ")));
t_47 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_48 = __nm_bdec(t_47);
t_49 = __nm_cat(&*(t_46), &*(t_48));
r_50 = { let mut __t = x_29; let __v = t_49; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_50 = x_29;
}
x_51 = r_50;
t_52 = v_1.f_0.clone();
t_53 = k_std_map_entries_3eabed40(t_52);
t_54 = x_51;
t_56 = 0u64;
t_57 = (t_53.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = t_53[__nm_ix(t_56)].clone();
t_59 = t_55.f_1.clone();
t_60 = t_59.f_0.clone();
t_61 = t_55.f_0.clone();
t_62 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_60, t_61);
t_63 = ((t_62) ^ (1u8));
if (t_63) != 0 {
t_64 = t_55.f_0.clone();
t_65 = t_64.f_0.clone();
t_66 = __nm_cat(&*(Arc::<str>::from("ledger unit ")), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(": declared under another name")));
r_68 = { let mut __t = t_54; let __v = t_67; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_68 = t_54;
}
x_69 = r_68;
t_70 = t_59.f_2.clone();
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstd_Option_28ed1865::C0 => {
r_91 = x_69;
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_71 = __f0.clone();
t_72 = v_71.f_1.clone();
x_73 = __nm_bofu(((t_72) as u128));
t_74 = Big::S(1i64);
t_75 = __nm_ble(t_74, x_73.clone());
t_76 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_77 = __nm_ble(x_73.clone(), t_76);
t_78 = ((t_75) & (t_77));
t_79 = ((t_78) ^ (1u8));
if (t_79) != 0 {
t_80 = t_55.f_0.clone();
t_81 = t_80.f_0.clone();
t_82 = __nm_cat(&*(Arc::<str>::from("ledger unit ")), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(": an expiry is one to ")));
t_84 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(&*(t_83), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(" periods, not ")));
t_88 = __nm_bdec(x_73);
t_89 = __nm_cat(&*(t_87), &*(t_88));
r_90 = { let mut __t = x_69; let __v = t_89; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_90 = x_69;
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
t_54 = r_91;
t_56 = (t_56).wrapping_add(1u64);
}
x_92 = t_54;
t_93 = v_1.f_1.clone();
t_94 = k_std_map_entries_e2bdb017(t_93);
t_95 = x_92;
t_97 = 0u64;
t_98 = (t_94.len() as u64);
'l_L_99: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_97) >= (t_98)) as u8)) != 0 {
break 'l_L_99;
} else {
}
t_96 = t_94[__nm_ix(t_97)].clone();
t_100 = t_96.f_1.clone();
t_101 = t_100.f_0.clone();
t_102 = t_96.f_0.clone();
t_103 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_101, t_102);
t_104 = ((t_103) ^ (1u8));
if (t_104) != 0 {
t_105 = t_96.f_0.clone();
t_106 = t_105.f_0.clone();
t_107 = __nm_cat(&*(Arc::<str>::from("ledger pool ")), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(": declared under another name")));
r_109 = { let mut __t = t_95; let __v = t_108; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_109 = t_95;
}
x_110 = r_109;
t_111 = t_96.f_0.clone();
t_112 = t_96.f_1.clone();
t_95 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u(v_1.clone(), t_111, t_112, x_110);
t_97 = (t_97).wrapping_add(1u64);
}
x_113 = t_95;
t_114 = v_1.f_2.clone();
t_115 = x_113;
t_117 = 0u64;
t_118 = (t_114.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = t_114[__nm_ix(t_117)].clone();
t_115 = k_strata_kernel_ledger_limit_problems_6737f82c_u(a0.clone(), t_116, t_115);
t_117 = (t_117).wrapping_add(1u64);
}
r_120 = t_115;
}
_ => {
__nm_trap();
}
}
}
return r_120;
}

pub fn k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(mut a0: u8) -> Big {
return Big::S(36i64);
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u(mut a0: Tstrata_types_LedgerDeclarations, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerPoolDecl, mut a3: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut v_1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>>);
let mut t_81: Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_LedgerPoolName>>| -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>);
let mut t_82: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_83: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_84: Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>> = (Arc::new(|_p0: Arc<Vec<Arc<str>>>| -> Arc<Vec<Arc<str>>> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>);
let mut r_85: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a2.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
r_86 = a3;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_3 = a0.f_1.clone();
t_4 = k_std_map_has_b0354769_u(t_2, t_3, v_1.clone());
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
t_6 = a1.f_0.clone();
t_7 = __nm_cat(&*(Arc::<str>::from("ledger pool ")), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(": its parent ")));
t_9 = v_1.f_0.clone();
t_10 = __nm_cat(&*(t_8), &*(t_9));
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(" is not a declared pool")));
r_85 = { let mut __t = a3; let __v = t_11; __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
} else {
t_80 = { let __c0 = a1.clone(); let __c1 = v_1.clone(); let __c2 = a0.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>> { k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_l_12(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>>) };
t_81 = (&*(t_80))(v_1);
t_82 = Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
t_83 = { let mut __t = t_82; let __v = a1; __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
t_84 = (&*(t_81))(t_83);
r_85 = (&*(t_84))(a3);
}
r_86 = r_85;
}
_ => {
__nm_trap();
}
}
}
return r_86;
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_l_12(mut cp_77: Tstrata_types_LedgerPoolName, mut cp_78: Tstrata_types_LedgerPoolName, mut cp_79: Tstd_Map_19741f96, mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>> {
let mut slf: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>>);
slf = { let __c0 = cp_77.clone(); let __c1 = cp_78.clone(); let __c2 = cp_79.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>> { k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_l_12(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>>) };
return { let __c0 = a0; let __c1 = cp_77; let __c2 = cp_78; let __c3 = cp_79; let __c4 = slf; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_LedgerPoolName>>| -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>> { k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_l_13(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>) };
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_l_13(mut cp_72: Tstrata_types_LedgerPoolName, mut cp_73: Tstrata_types_LedgerPoolName, mut cp_74: Tstrata_types_LedgerPoolName, mut cp_75: Tstd_Map_19741f96, mut cp_76: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>>, mut a0: Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = cp_72; let __c1 = cp_73; let __c2 = cp_74; let __c3 = a0; let __c4 = cp_75; let __c5 = cp_76; (Arc::new(move |_a0: Arc<Vec<Arc<str>>>| -> Arc<Vec<Arc<str>>> { k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_l_14(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_l_14(mut cp_15: Tstrata_types_LedgerPoolName, mut cp_16: Tstrata_types_LedgerPoolName, mut cp_21: Tstrata_types_LedgerPoolName, mut cp_28: Arc<Vec<Tstrata_types_LedgerPoolName>>, mut cp_32: Tstd_Map_19741f96, mut cp_65: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>>, mut a0: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_17: u8 = 0u8;
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>);
let mut t_29: u8 = 0u8;
let mut x_30: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_33: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Big = Big::default();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Big = Big::default();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut r_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_48: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_49: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: u8 = 0u8;
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Big = Big::default();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Big = Big::default();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut r_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_64: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_66: Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_LedgerPoolName>>| -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPoolName>>) -> Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>>);
let mut t_67: Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>> = (Arc::new(|_p0: Arc<Vec<Arc<str>>>| -> Arc<Vec<Arc<str>>> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>>>);
let mut r_68: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_17 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(cp_15.clone(), cp_16.clone());
if (t_17) != 0 {
t_18 = cp_16.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("ledger pool ")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(": account-cycle: the parent ")));
t_22 = cp_21.f_0.clone();
t_23 = __nm_cat(&*(t_20), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(" would make the pool its own ancestor")));
r_71 = { let mut __t = a0; let __v = t_24; __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
} else {
t_27 = { let __c0 = cp_15.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_29 = k_std_array_any_30dea2ad_u(t_27, cp_28.clone());
if (t_29) != 0 {
r_70 = a0;
} else {
x_30 = { let mut __t = cp_28; let __v = cp_15.clone(); __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
t_31 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_33 = k_std_map_get_9b4ae5b4_u(t_31, cp_32, cp_15);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_3b4505b3::C0 => {
t_34 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_35 = __nm_bofu((((x_30.len() as u64)) as u128));
t_36 = __nm_blt(t_34, t_35);
if (t_36) != 0 {
t_37 = cp_16.f_0.clone();
t_38 = __nm_cat(&*(Arc::<str>::from("ledger pool ")), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(": account-depth: ")));
t_40 = __nm_bofu((((x_30.len() as u64)) as u128));
t_41 = __nm_bdec(t_40);
t_42 = __nm_cat(&*(t_39), &*(t_41));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(" pools in a chain of parents is more than the maximum of ")));
t_44 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_45 = __nm_bdec(t_44);
t_46 = __nm_cat(&*(t_43), &*(t_45));
r_47 = { let mut __t = a0; let __v = t_46; __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
} else {
r_47 = a0;
}
r_69 = r_47;
}
__nm_Tstd_Option_3b4505b3::C1(__f0) => {
v_48 = __f0.clone();
t_49 = v_48.f_2.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
t_50 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_51 = __nm_bofu((((x_30.len() as u64)) as u128));
t_52 = __nm_blt(t_50, t_51);
if (t_52) != 0 {
t_53 = cp_16.f_0.clone();
t_54 = __nm_cat(&*(Arc::<str>::from("ledger pool ")), &*(t_53));
t_55 = __nm_cat(&*(t_54), &*(Arc::<str>::from(": account-depth: ")));
t_56 = __nm_bofu((((x_30.len() as u64)) as u128));
t_57 = __nm_bdec(t_56);
t_58 = __nm_cat(&*(t_55), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(" pools in a chain of parents is more than the maximum of ")));
t_60 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_61 = __nm_bdec(t_60);
t_62 = __nm_cat(&*(t_59), &*(t_61));
r_63 = { let mut __t = a0; let __v = t_62; __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
} else {
r_63 = a0;
}
r_68 = r_63;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_64 = __f0.clone();
t_66 = (&*(cp_65))(v_64);
t_67 = (&*(t_66))(x_30);
r_68 = (&*(t_67))(a0);
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
r_71 = r_70;
}
return r_71;
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_l_25(mut cp_26: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> u8 {
return k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a0, cp_26);
}

pub fn k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(mut a0: u8) -> Big {
return Big::S(64i64);
}

pub fn k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(mut a0: u8) -> Big {
return Big::S(262144i64);
}

pub fn k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_limits_encoded_len_e589fe17(mut a0: Tstrata_types_Value) -> Big {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_json_str_types_Value_7f808bc4(a0);
return __nm_bofu(((__nm_sblen(&*(t_0))) as u128));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut x_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_11: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_12: u32 = 0u32;
let mut t_13: u8 = 0u8;
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_21: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_26: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_27: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut t_46: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_47: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_48: Tstrata_types_DataSubject = Tstrata_types_DataSubject::__nm_zero();
let mut v_49: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_51: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_52: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_53: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut v_62: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_63: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut t_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut r_80: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_81: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_85: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut v_86: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_91: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_92: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_93: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut v_98: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_99: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_100: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_101: u8 = 0u8;
let mut t_102: u8 = 0u8;
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut r_107: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_108: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_109: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_110: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_111: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_114: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut r_121: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_123: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut v_125: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_127: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = a1;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.object_meta.problems");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.clone();
t_8 = t_7.f_0.clone();
x_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(": ")));
t_10 = t_3.f_4.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_37 = t_2;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_11 = __f0.clone();
t_12 = v_11.f_0.clone();
t_13 = (((t_12) == (0u32)) as u8);
if (t_13) != 0 {
t_14 = __nm_cat(&*(x_9.clone()), &*(Arc::<str>::from("retention is at least one day")));
r_15 = { let mut __t = t_2; let __v = t_14; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_15 = t_2;
}
x_16 = r_15;
t_17 = v_11.f_1.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_RetentionStart::C0 => {
r_36 = x_16;
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_36 = x_16;
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_18 = __f0.clone();
t_19 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_20 = t_3.f_2.clone();
t_21 = k_std_map_get_57f6cd71_u(t_19, t_20, v_18.clone());
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_22 = __nm_cat(&*(x_9.clone()), &*(Arc::<str>::from("retention counts from unknown field ")));
t_23 = v_18.f_0.clone();
t_24 = __nm_cat(&*(t_22), &*(t_23));
r_35 = { let mut __t = x_16; let __v = t_24; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_25 = __f0.clone();
t_26 = v_25.f_2.clone();
t_27 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
t_28 = k_strata_types_FieldType_eq_ed28b960_u(t_26, t_27);
t_29 = ((t_28) ^ (1u8));
if (t_29) != 0 {
t_30 = __nm_cat(&*(x_9.clone()), &*(Arc::<str>::from("retention counts from ")));
t_31 = v_18.f_0.clone();
t_32 = __nm_cat(&*(t_30), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(", which is not a timestamp")));
r_34 = { let mut __t = x_16; let __v = t_33; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_34 = x_16;
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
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
x_38 = r_37;
t_39 = t_3.f_2.clone();
t_40 = k_std_map_values_e3472a93(t_39);
t_41 = x_38;
t_43 = 0u64;
t_44 = (t_40.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.object_meta.problems");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = t_40[__nm_ix(t_43)].clone();
t_46 = t_42.f_7.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_83 = t_41;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_47 = __f0.clone();
t_48 = v_47.f_1.clone();
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstrata_types_DataSubject::C0 => {
r_82 = t_41;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_49 = __f0.clone();
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = t_3.f_2.clone();
t_52 = k_std_map_get_57f6cd71_u(t_50, t_51, v_49.clone());
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_53 = t_3.f_0.clone();
t_54 = t_53.f_0.clone();
t_55 = __nm_cat(&*(t_54), &*(Arc::<str>::from(".")));
t_56 = t_42.f_0.clone();
t_57 = t_56.f_0.clone();
t_58 = __nm_cat(&*(t_55), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(": the subject of its personal data is unknown field ")));
t_60 = v_49.f_0.clone();
t_61 = __nm_cat(&*(t_59), &*(t_60));
r_81 = { let mut __t = t_41; let __v = t_61; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_62 = __f0.clone();
t_63 = v_62.f_2.clone();
t_64 = k_strata_kernel_object_meta_subject_holds__18503fb4(t_63);
t_65 = ((t_64) ^ (1u8));
if (t_65) != 0 {
t_66 = t_3.f_0.clone();
t_67 = t_66.f_0.clone();
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(".")));
t_69 = t_42.f_0.clone();
t_70 = t_69.f_0.clone();
t_71 = __nm_cat(&*(t_68), &*(t_70));
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(": the subject of its personal data is field ")));
t_73 = v_49.f_0.clone();
t_74 = __nm_cat(&*(t_72), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(", which is a ")));
t_76 = v_62.f_2.clone();
t_77 = k_strata_kernel_types_FieldType_name_f8696b0f(t_76);
t_78 = __nm_cat(&*(t_75), &*(t_77));
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from("; a subject field holds a principal id held as text (or a list of text)")));
r_80 = { let mut __t = t_41; let __v = t_79; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_80 = t_41;
}
r_81 = r_80;
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
}
_ => {
__nm_trap();
}
}
}
t_41 = r_83;
t_43 = (t_43).wrapping_add(1u64);
}
x_84 = t_41;
t_85 = t_3.f_5.clone();
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_87 = x_84;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_86 = __f0.clone();
r_87 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u(a0.clone(), t_3.clone(), v_86, x_84);
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
t_89 = t_3.f_6.clone();
{ let __nm_s = t_89;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_109 = x_88;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_90 = __f0.clone();
t_91 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_92 = t_3.f_2.clone();
t_93 = k_std_map_get_57f6cd71_u(t_91, t_92, v_90.clone());
{ let __nm_s = t_93;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_94 = __nm_cat(&*(x_9.clone()), &*(Arc::<str>::from("language field ")));
t_95 = v_90.f_0.clone();
t_96 = __nm_cat(&*(t_94), &*(t_95));
t_97 = __nm_cat(&*(t_96), &*(Arc::<str>::from(" is not a field")));
r_108 = { let mut __t = x_88; let __v = t_97; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_98 = __f0.clone();
t_99 = v_98.f_2.clone();
t_100 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C7) };
t_101 = k_strata_types_FieldType_eq_ed28b960_u(t_99, t_100);
t_102 = ((t_101) ^ (1u8));
if (t_102) != 0 {
t_103 = __nm_cat(&*(x_9.clone()), &*(Arc::<str>::from("language field ")));
t_104 = v_90.f_0.clone();
t_105 = __nm_cat(&*(t_103), &*(t_104));
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from(" does not have the language type")));
r_107 = { let mut __t = x_88; let __v = t_106; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_107 = x_88;
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
r_109 = r_108;
}
_ => {
__nm_trap();
}
}
}
x_110 = r_109;
t_111 = t_3.f_7.clone();
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_127 = x_110;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_112 = __f0.clone();
t_113 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_114 = t_3.f_2.clone();
t_115 = k_std_map_has_e02d1ba1_u(t_113, t_114, v_112.clone());
t_116 = ((t_115) ^ (1u8));
if (t_116) != 0 {
t_117 = __nm_cat(&*(x_9.clone()), &*(Arc::<str>::from("translation group ")));
t_118 = v_112.f_0.clone();
t_119 = __nm_cat(&*(t_117), &*(t_118));
t_120 = __nm_cat(&*(t_119), &*(Arc::<str>::from(" is not a field")));
r_121 = { let mut __t = x_110; let __v = t_120; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_121 = x_110;
}
x_122 = r_121;
t_123 = t_3.f_6.clone();
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
t_124 = __nm_cat(&*(x_9), &*(Arc::<str>::from("a translation group needs a language field")));
r_126 = { let mut __t = x_122; let __v = t_124; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_125 = __f0.clone();
r_126 = x_122;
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
t_2 = r_127;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_PublicationDef, mut a3: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut x_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Arc<str> = Arc::<str>::from("");
let mut x_3: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_11: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut x_12: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_13: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut x_14: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_16: u8 = 0u8;
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut r_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_24: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut t_25: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut t_26: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut r_35: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut v_36: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_37: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut x_38: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut x_46: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_47: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_51: u8 = 0u8;
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut r_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_60: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_63: u8 = 0u8;
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut r_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_75: u8 = 0u8;
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut r_81: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_86: u8 = 0u8;
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut r_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_97: u8 = 0u8;
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut r_103: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_105: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_106: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_107: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_108: Arc<str> = Arc::<str>::from("");
let mut r_109: u8 = 0u8;
let mut v_110: Arc<str> = Arc::<str>::from("");
let mut r_111: u8 = 0u8;
let mut t_112: u8 = 0u8;
let mut t_113: u8 = 0u8;
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_117: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_118: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_119: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut v_124: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_125: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_126: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_127: u8 = 0u8;
let mut t_128: u8 = 0u8;
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut r_133: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_135: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_137: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_138: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_139: u8 = 0u8;
let mut v_140: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_141: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_142: u8 = 0u8;
let mut t_143: u8 = 0u8;
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut r_147: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_148: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_149: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_150: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_152: u8 = 0u8;
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut r_157: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_158: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_159: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = a1.f_0.clone();
t_1 = x_0.f_0.clone();
x_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(": publication")));
x_3 = a1.f_2.clone();
x_4 = a2.f_0.clone();
x_5 = a2.f_1.clone();
x_6 = a2.f_2.clone();
x_7 = a2.f_3.clone();
x_8 = a2.f_4.clone();
x_9 = a2.f_5.clone();
x_10 = a2.f_6.clone();
x_11 = a2.f_7.clone();
x_12 = a2.f_8.clone();
x_13 = a0.f_7.clone();
x_14 = a0.f_11.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = k_std_map_has_e02d1ba1_u(t_15, x_3.clone(), x_4.clone());
if (t_16) != 0 {
r_21 = a3;
} else {
t_17 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": state field ")));
t_18 = x_4.f_0.clone();
t_19 = __nm_cat(&*(t_17), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" is not a field")));
r_21 = { let mut __t = a3; let __v = t_20; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
x_22 = r_21;
t_23 = k_std_map_values_c92b1204(x_13.clone());
t_24 = Tstd_Option_357aef69 { v: Arc::new(__nm_Tstd_Option_357aef69::C0) };
t_25 = t_24;
t_27 = 0u64;
t_28 = (t_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.object_meta.publication_problems");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = t_23[__nm_ix(t_27)].clone();
{ let __nm_s = t_25.clone();
match &*__nm_s.v {
__nm_Tstd_Option_357aef69::C0 => {
t_30 = t_26.f_1.clone();
t_31 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_30, x_0.clone());
t_32 = t_26.f_2.clone();
t_33 = k_strata_types_FieldId_eq_929a38f5_u(t_32, x_4.clone());
t_34 = ((t_31) & (t_33));
if (t_34) != 0 {
r_35 = Tstd_Option_357aef69 { v: Arc::new(__nm_Tstd_Option_357aef69::C1(t_26)) };
} else {
r_35 = Tstd_Option_357aef69 { v: Arc::new(__nm_Tstd_Option_357aef69::C0) };
}
r_37 = r_35;
}
__nm_Tstd_Option_357aef69::C1(__f0) => {
v_36 = __f0.clone();
r_37 = t_25;
}
_ => {
__nm_trap();
}
}
}
t_25 = r_37;
t_27 = (t_27).wrapping_add(1u64);
}
x_38 = t_25;
{ let __nm_s = x_38;
match &*__nm_s.v {
__nm_Tstd_Option_357aef69::C0 => {
t_39 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": no workflow of ")));
t_40 = x_0.f_0.clone();
t_41 = __nm_cat(&*(t_39), &*(t_40));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(" runs on the state field ")));
t_43 = x_4.f_0.clone();
t_44 = __nm_cat(&*(t_42), &*(t_43));
r_106 = { let mut __t = x_22; let __v = t_44; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_357aef69::C1(__f0) => {
v_45 = __f0.clone();
x_46 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(v_45.clone());
x_47 = v_45.f_0.clone();
t_48 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_5)) };
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_58 = x_22;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_49 = __f0.clone();
t_50 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_51 = k_std_set_has_d3ea80de_u(t_50, x_46.clone(), v_49.clone());
if (t_51) != 0 {
r_57 = x_22;
} else {
t_52 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": ")));
t_53 = __nm_cat(&*(t_52), &*(v_49));
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(" is not a state of the workflow ")));
t_55 = x_47.f_0.clone();
t_56 = __nm_cat(&*(t_54), &*(t_55));
r_57 = { let mut __t = x_22; let __v = t_56; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
t_60 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_6)) };
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_70 = x_59;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_61 = __f0.clone();
t_62 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_63 = k_std_set_has_d3ea80de_u(t_62, x_46.clone(), v_61.clone());
if (t_63) != 0 {
r_69 = x_59;
} else {
t_64 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": ")));
t_65 = __nm_cat(&*(t_64), &*(v_61));
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from(" is not a state of the workflow ")));
t_67 = x_47.f_0.clone();
t_68 = __nm_cat(&*(t_66), &*(t_67));
r_69 = { let mut __t = x_59; let __v = t_68; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_82 = x_71;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_73 = __f0.clone();
t_74 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_75 = k_std_set_has_d3ea80de_u(t_74, x_46.clone(), v_73.clone());
if (t_75) != 0 {
r_81 = x_71;
} else {
t_76 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": ")));
t_77 = __nm_cat(&*(t_76), &*(v_73));
t_78 = __nm_cat(&*(t_77), &*(Arc::<str>::from(" is not a state of the workflow ")));
t_79 = x_47.f_0.clone();
t_80 = __nm_cat(&*(t_78), &*(t_79));
r_81 = { let mut __t = x_71; let __v = t_80; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_93 = x_83;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_84 = __f0.clone();
t_85 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_86 = k_std_set_has_d3ea80de_u(t_85, x_46.clone(), v_84.clone());
if (t_86) != 0 {
r_92 = x_83;
} else {
t_87 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": ")));
t_88 = __nm_cat(&*(t_87), &*(v_84));
t_89 = __nm_cat(&*(t_88), &*(Arc::<str>::from(" is not a state of the workflow ")));
t_90 = x_47.f_0.clone();
t_91 = __nm_cat(&*(t_89), &*(t_90));
r_92 = { let mut __t = x_83; let __v = t_91; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
x_94 = r_93;
{ let __nm_s = x_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_104 = x_94;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_95 = __f0.clone();
t_96 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_97 = k_std_set_has_d3ea80de_u(t_96, x_46, v_95.clone());
if (t_97) != 0 {
r_103 = x_94;
} else {
t_98 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": ")));
t_99 = __nm_cat(&*(t_98), &*(v_95));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(" is not a state of the workflow ")));
t_101 = x_47.f_0.clone();
t_102 = __nm_cat(&*(t_100), &*(t_101));
r_103 = { let mut __t = x_94; let __v = t_102; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_104 = r_103;
}
_ => {
__nm_trap();
}
}
}
x_105 = r_104;
r_106 = x_105;
}
_ => {
__nm_trap();
}
}
}
x_107 = r_106;
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_108 = __f0.clone();
r_109 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_9;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_111 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_110 = __f0.clone();
r_111 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_112 = (((r_109) == (r_111)) as u8);
t_113 = ((t_112) ^ (1u8));
if (t_113) != 0 {
t_114 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": in-review and approved are declared together, or not at all")));
r_115 = { let mut __t = x_107; let __v = t_114; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
} else {
r_115 = x_107;
}
x_116 = r_115;
{ let __nm_s = x_10;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_135 = x_116;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_117 = __f0.clone();
t_118 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_119 = k_std_map_get_57f6cd71_u(t_118, x_3.clone(), v_117.clone());
{ let __nm_s = x_119;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_120 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": time field ")));
t_121 = v_117.f_0.clone();
t_122 = __nm_cat(&*(t_120), &*(t_121));
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(" is not a field")));
r_134 = { let mut __t = x_116; let __v = t_123; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_124 = __f0.clone();
t_125 = v_124.f_2.clone();
t_126 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
t_127 = k_strata_types_FieldType_eq_ed28b960_u(t_125, t_126);
t_128 = ((t_127) ^ (1u8));
if (t_128) != 0 {
t_129 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": time field ")));
t_130 = v_117.f_0.clone();
t_131 = __nm_cat(&*(t_129), &*(t_130));
t_132 = __nm_cat(&*(t_131), &*(Arc::<str>::from(" is not a timestamp")));
r_133 = { let mut __t = x_116; let __v = t_132; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
} else {
r_133 = x_116;
}
r_134 = r_133;
}
_ => {
__nm_trap();
}
}
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
x_136 = r_135;
{ let __nm_s = x_11;
match &*__nm_s.v {
__nm_Tstd_Option_95a49c0d::C0 => {
r_148 = x_136;
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_137 = __f0.clone();
t_138 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_139 = k_std_map_has_7cb01060_u(t_138, x_13, v_137.clone());
{ let __nm_s = x_14;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_142 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_140 = __f0.clone();
t_141 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_142 = k_std_map_has_c4ce051a_u(t_141, v_140, v_137.clone());
}
_ => {
__nm_trap();
}
}
}
t_143 = ((t_139) | (r_142));
if (t_143) != 0 {
r_147 = x_136;
} else {
t_144 = __nm_cat(&*(x_2.clone()), &*(Arc::<str>::from(": unknown review workflow ")));
t_145 = v_137.f_0.clone();
t_146 = __nm_cat(&*(t_144), &*(t_145));
r_147 = { let mut __t = x_136; let __v = t_146; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_148 = r_147;
}
_ => {
__nm_trap();
}
}
}
x_149 = r_148;
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_158 = x_149;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_150 = __f0.clone();
t_151 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_152 = k_std_map_has_e02d1ba1_u(t_151, x_3, v_150.clone());
if (t_152) != 0 {
r_157 = x_149;
} else {
t_153 = __nm_cat(&*(x_2), &*(Arc::<str>::from(": review run field ")));
t_154 = v_150.f_0.clone();
t_155 = __nm_cat(&*(t_153), &*(t_154));
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" is not a field")));
r_157 = { let mut __t = x_149; let __v = t_156; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_158 = r_157;
}
_ => {
__nm_trap();
}
}
}
x_159 = r_158;
return x_159;
}

pub fn k_strata_kernel_object_meta_subject_holds__18503fb4(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_7: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = v_2;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_9;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_13;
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

pub fn k_strata_kernel_read_visible_a84b410e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Record, mut a3: Tstrata_types_Timestamp) -> u8 {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_4: Tstrata_kernel_rules_Subject = Tstrata_kernel_rules_Subject::__nm_zero();
let mut t_5: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_6: Tstd_Tuple2_2c640bef = Tstd_Tuple2_2c640bef::__nm_zero();
t_0 = a0.f_5.clone();
t_1 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_2 = a2.f_1.clone();
t_3 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_2)) };
t_4 = k_strata_kernel_rules_Subject_stored_2b30de6e(a2);
t_5 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
t_6 = k_strata_kernel_rules_authorize_6067ffab_u(a0, t_0, a1, a3, t_1, t_3, t_4, t_5);
return t_6.f_0.clone();
}

pub fn k_strata_kernel_rewrite_carry_fields_53719a60_u(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_53439446, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_8ff63fca {
let mut t_0: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut t_1: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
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
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut v_73: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_74: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_82: u8 = 0u8;
let mut t_83: u8 = 0u8;
let mut t_84: u8 = 0u8;
let mut t_85: u8 = 0u8;
let mut t_86: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_87: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_88: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_90: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_91: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_92: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_93: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_94: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_105: u8 = 0u8;
let mut t_106: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_107: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_108: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_109: u8 = 0u8;
let mut t_110: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
let mut v_111: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_112: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_113: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut r_122: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_123: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_124: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut r_125: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_126: Arc<str> = Arc::<str>::from("");
let mut v_127: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_128: Arc<str> = Arc::<str>::from("");
let mut v_129: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_130: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_131: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_132: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_133: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_134: Arc<str> = Arc::<str>::from("");
let mut r_135: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
t_0 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(a2)) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.rewrite.carry_fields");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8ff63fca::C0(__f0) => {
v_6 = __f0.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
v_15 = __f4.clone();
v_16 = __f5.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_23 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_26 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_27 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_28 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_29 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_30 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_31 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_32 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_33 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_34 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_35 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_36 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_37 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_38 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_39 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_44 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_45 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_46 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_47 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_48 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_49 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_50 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_51 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_54 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_57 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_60 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_63 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_66 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_67 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_68 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_69 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_70 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_71 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_72 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_73 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_74 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_77 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_78 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
t_82 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_79, a1.clone());
t_83 = k_strata_types_FieldId_eq_929a38f5_u(v_80.clone(), v_81.clone());
t_84 = ((t_83) ^ (1u8));
t_85 = ((t_82) & (t_84));
if (t_85) != 0 {
t_86 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_87 = k_std_map_get_3d9cea3a_u(t_86, v_6.clone(), v_80.clone());
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_93 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_88 = __f0.clone();
t_89 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_90 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_91 = k_std_map_remove_2e3a8cee_u(t_90, v_6, v_80);
t_92 = k_std_map_insert_a112722b_u(t_89, t_91, v_81, v_88);
r_93 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(t_92)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
} else {
r_94 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
r_133 = r_94;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
v_98 = __f3.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
v_102 = __f3.clone();
v_103 = __f4.clone();
v_104 = __f5.clone();
t_105 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_99, a1.clone());
if (t_105) != 0 {
t_106 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_107 = k_std_map_get_3d9cea3a_u(t_106, v_6.clone(), v_100.clone());
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_124 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_108 = __f0.clone();
t_109 = k_strata_kernel_types_Value_is_null_1f043704(v_108.clone());
if (t_109) != 0 {
r_123 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
} else {
t_110 = k_strata_kernel_evolution_recode_6acddfe3_u(v_102, v_108, a3.clone());
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fb6d630f::C0(__f0) => {
v_111 = __f0.clone();
t_112 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_113 = k_std_map_insert_a112722b_u(t_112, v_6, v_100, v_111);
r_122 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(t_113)) };
}
__nm_Tstrata_types_Result_fb6d630f::C1(__f0) => {
v_114 = __f0.clone();
t_115 = a1.f_0.clone();
t_116 = v_100.f_0.clone();
t_117 = __nm_cat(&*(Arc::<str>::from(": ")), &*(v_114));
t_118 = __nm_cat(&*(t_116), &*(t_117));
t_119 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_118));
t_120 = __nm_cat(&*(t_115), &*(t_119));
t_121 = __nm_cat(&*(Arc::<str>::from("re-encoding ")), &*(t_120));
r_122 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C1(t_121)) };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
} else {
r_125 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
r_133 = r_125;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_128 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_129 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_130 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_131 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_132 = __f0.clone();
r_133 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C0(v_6)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_133;
}
__nm_Tstrata_types_Result_8ff63fca::C1(__f0) => {
v_134 = __f0.clone();
r_135 = Tstrata_types_Result_8ff63fca { v: Arc::new(__nm_Tstrata_types_Result_8ff63fca::C1(v_134)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_135;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_TenantSchema) -> Tstrata_types_Result_eb1aed80 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_4: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut t_5: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_26: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_29: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_30: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_31: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_32: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_33: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_34: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_35: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_36: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_37: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_38: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_39: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_40: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_41: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_42: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_43: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_44: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_45: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_50: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_51: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_52: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_53: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_54: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_55: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_56: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_57: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: u8 = 0u8;
let mut v_72: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_73: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_74: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_75: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_76: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_77: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_78: Arc<str> = Arc::<str>::from("");
let mut v_79: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_80: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_91: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_207: Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8> = (Arc::new(|_p0: Tstrata_types_SchemaChange| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>);
let mut t_208: Big = Big::default();
let mut t_209: Big = Big::default();
let mut t_210: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut t_211: u8 = 0u8;
let mut t_212: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_223: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_224: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_225: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_226: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_227: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut t_228: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut t_229: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut t_230: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_231: u64 = 0u64;
let mut t_232: u64 = 0u64;
let mut v_234: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut t_235: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_236: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_237: u8 = 0u8;
let mut t_238: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_242: u64 = 0u64;
let mut t_243: Big = Big::default();
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Arc<str> = Arc::<str>::from("");
let mut t_251: Arc<str> = Arc::<str>::from("");
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_261: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_262: u8 = 0u8;
let mut t_263: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_264: u8 = 0u8;
let mut t_265: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_269: u64 = 0u64;
let mut t_270: Big = Big::default();
let mut t_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut t_284: Arc<str> = Arc::<str>::from("");
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_288: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_289: i64 = 0i64;
let mut t_290: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_291: u8 = 0u8;
let mut t_292: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_296: u64 = 0u64;
let mut t_297: Big = Big::default();
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Arc<str> = Arc::<str>::from("");
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Arc<str> = Arc::<str>::from("");
let mut t_306: Arc<str> = Arc::<str>::from("");
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Arc<str> = Arc::<str>::from("");
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_315: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_318: u8 = 0u8;
let mut t_319: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_320: Arc<str> = Arc::<str>::from("");
let mut t_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_323: u64 = 0u64;
let mut t_324: Big = Big::default();
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut t_328: Arc<str> = Arc::<str>::from("");
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Arc<str> = Arc::<str>::from("");
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_342: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_343: i64 = 0i64;
let mut t_344: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_345: u8 = 0u8;
let mut t_346: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_350: u64 = 0u64;
let mut t_351: Big = Big::default();
let mut t_352: Arc<str> = Arc::<str>::from("");
let mut t_353: Arc<str> = Arc::<str>::from("");
let mut t_354: Arc<str> = Arc::<str>::from("");
let mut t_355: Arc<str> = Arc::<str>::from("");
let mut t_356: Arc<str> = Arc::<str>::from("");
let mut t_357: Arc<str> = Arc::<str>::from("");
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Arc<str> = Arc::<str>::from("");
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_369: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_370: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_371: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_372: Tstd_Option_f5777061 = Tstd_Option_f5777061::__nm_zero();
let mut t_373: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_374: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_375: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_376: Tstd_Tuple2_28aefa8c = Tstd_Tuple2_28aefa8c::__nm_zero();
let mut t_377: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut v_378: Tstd_Tuple2_28aefa8c = Tstd_Tuple2_28aefa8c::__nm_zero();
let mut t_379: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_380: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_381: u8 = 0u8;
let mut t_382: u8 = 0u8;
let mut t_383: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_384: Arc<str> = Arc::<str>::from("");
let mut t_385: Arc<str> = Arc::<str>::from("");
let mut t_386: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_387: u64 = 0u64;
let mut t_388: Big = Big::default();
let mut t_389: Arc<str> = Arc::<str>::from("");
let mut t_390: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_391: u64 = 0u64;
let mut t_392: Big = Big::default();
let mut t_393: Arc<str> = Arc::<str>::from("");
let mut t_394: Arc<str> = Arc::<str>::from("");
let mut t_395: u64 = 0u64;
let mut t_396: Big = Big::default();
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Arc<str> = Arc::<str>::from("");
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Arc<str> = Arc::<str>::from("");
let mut t_404: Arc<str> = Arc::<str>::from("");
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Arc<str> = Arc::<str>::from("");
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Arc<str> = Arc::<str>::from("");
let mut t_412: Arc<str> = Arc::<str>::from("");
let mut t_413: Arc<str> = Arc::<str>::from("");
let mut t_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Arc<str> = Arc::<str>::from("");
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_420: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut r_421: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_422: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_423: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_424: u8 = 0u8;
let mut t_425: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Arc<str> = Arc::<str>::from("");
let mut t_428: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_429: u64 = 0u64;
let mut t_430: Big = Big::default();
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Arc<str> = Arc::<str>::from("");
let mut t_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Arc<str> = Arc::<str>::from("");
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut t_439: Arc<str> = Arc::<str>::from("");
let mut t_440: Arc<str> = Arc::<str>::from("");
let mut t_441: Arc<str> = Arc::<str>::from("");
let mut t_442: Arc<str> = Arc::<str>::from("");
let mut t_443: Arc<str> = Arc::<str>::from("");
let mut t_444: Arc<str> = Arc::<str>::from("");
let mut t_445: Arc<str> = Arc::<str>::from("");
let mut t_446: Arc<str> = Arc::<str>::from("");
let mut t_447: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_448: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut r_449: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_450: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_451: Tstrata_types_Result_de2120fa = Tstrata_types_Result_de2120fa::__nm_zero();
let mut v_452: Tstd_Map_4e40862c = Tstd_Map_4e40862c::__nm_zero();
let mut t_453: Arc<Vec<Tstd_Tuple2_77d97577>> = Arc::new(Vec::new());
let mut t_454: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_455: Tstd_Tuple2_77d97577 = Tstd_Tuple2_77d97577::__nm_zero();
let mut t_456: u64 = 0u64;
let mut t_457: u64 = 0u64;
let mut t_459: Tstd_Tuple2_28aefa8c = Tstd_Tuple2_28aefa8c::__nm_zero();
let mut t_460: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_461: u8 = 0u8;
let mut t_462: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_463: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_464: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_465: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_466: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_467: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_468: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_469: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_470: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_471: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_472: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_473: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_474: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_475: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_476: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_477: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_478: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_479: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut v_480: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_481: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_482: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_483: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut r_484: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut r_485: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_486: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_487: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_488: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_489: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_490: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_491: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_492: Arc<str> = Arc::<str>::from("");
let mut v_493: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_494: Arc<str> = Arc::<str>::from("");
let mut v_495: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_496: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_497: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_498: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_499: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_500: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_501: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = k_std_map_empty_a7660f87();
t_4 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(t_3)) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.rewrite.plan_moves");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_2[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_eb1aed80::C0(__f0) => {
v_10 = __f0.clone();
t_11 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_6.clone())))) != 0 {
__nm_fail("strata.kernel.rewrite.plan_moves", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_12 = a1[__nm_ix(((__nm_btos(t_6.clone())) as u64))].clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
v_21 = __f4.clone();
v_22 = __f5.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_29 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_32 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_33 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_34 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_35 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_36 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_37 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_38 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_39 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_40 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_41 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_42 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_43 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_44 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_45 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_50 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_51 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_52 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_53 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_54 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_55 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_56 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_57 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_60 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_63 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_66 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_69 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_72 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_73 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_74 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_75 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_76 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_77 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_78 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_79 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_80 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_83 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_84 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
v_87 = __f2.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
v_91 = __f3.clone();
t_207 = { let __c0 = v_88.clone(); let __c1 = v_89.clone(); let __c2 = v_90.clone(); (Arc::new(move |_a0: Tstrata_types_SchemaChange| -> u8 { k_strata_kernel_rewrite_plan_moves_853e1f6c_u_l_92(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SchemaChange) -> u8>) };
t_208 = Big::S(0i64);
t_209 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_208.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(t_209.clone(), t_208.clone())) | (__nm_blt(__nm_bsub(t_209.clone(), t_208.clone()), t_6.clone())))))))) != 0 {
__nm_fail("strata.kernel.rewrite.plan_moves", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_210 = __nm_arr_slice("strata.kernel.rewrite.plan_moves", a1.clone(), ((__nm_btos(t_208)) as u64), ((__nm_btos(t_6)) as u64));
t_211 = k_std_array_any_fdb59c1b_u(t_207, t_210);
if (t_211) != 0 {
t_212 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_213 = v_88.f_0.clone();
t_214 = v_89.f_0.clone();
t_215 = v_90.f_0.clone();
t_216 = __nm_cat(&*(t_215), &*(Arc::<str>::from("; make the move a change of its own")));
t_217 = __nm_cat(&*(Arc::<str>::from(": an earlier change of the list renames, moves or retypes it or ")), &*(t_216));
t_218 = __nm_cat(&*(t_214), &*(t_217));
t_219 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_218));
t_220 = __nm_cat(&*(t_213), &*(t_219));
t_221 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_220));
t_222 = k_strata_kernel_intent_DomainError_new_996df661_u(t_212, t_221);
r_485 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(t_222)) };
} else {
t_223 = k_strata_kernel_rewrite_reached_63eaa4d7_u(a2.clone(), v_88.clone(), v_90.clone());
{ let __nm_s = t_223;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_484 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_224 = __f0.clone();
t_225 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0.clone(), v_88.clone());
{ let __nm_s = t_225;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_226 = __f0.clone();
t_227 = k_std_map_empty_07745ef7();
t_228 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(t_227)) };
t_229 = t_228;
t_231 = 0u64;
t_232 = (v_226.len() as u64);
'l_L_233: loop {
__nm_tick("strata.kernel.rewrite.plan_moves");
if ((((t_231) >= (t_232)) as u8)) != 0 {
break 'l_L_233;
} else {
}
t_230 = v_226[__nm_ix(t_231)].clone();
{ let __nm_s = t_229;
match &*__nm_s.v {
__nm_Tstrata_types_Result_de2120fa::C0(__f0) => {
v_234 = __f0.clone();
t_235 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_90.clone());
{ let __nm_s = t_235;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
t_236 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_237 = k_strata_kernel_types_Value_is_null_1f043704(t_236);
if (t_237) != 0 {
r_261 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_238 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_239 = v_88.f_0.clone();
t_240 = v_89.f_0.clone();
t_241 = t_230.f_0.clone();
t_242 = t_241.f_0.clone();
t_243 = __nm_bofu(((t_242) as u128));
t_244 = __nm_bdec(t_243);
t_245 = v_88.f_0.clone();
t_246 = v_90.f_0.clone();
t_247 = v_224.f_0.clone();
t_248 = __nm_cat(&*(t_247), &*(Arc::<str>::from("; the value would be lost")));
t_249 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_248));
t_250 = __nm_cat(&*(t_246), &*(t_249));
t_251 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_250));
t_252 = __nm_cat(&*(t_245), &*(t_251));
t_253 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_252));
t_254 = __nm_cat(&*(t_244), &*(t_253));
t_255 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_254));
t_256 = __nm_cat(&*(t_240), &*(t_255));
t_257 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_256));
t_258 = __nm_cat(&*(t_239), &*(t_257));
t_259 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_258));
t_260 = k_strata_kernel_intent_DomainError_new_996df661_u(t_238, t_259);
r_261 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_260)) };
}
r_449 = r_261;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_262 = __f0.clone();
t_263 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_264 = k_strata_kernel_types_Value_is_null_1f043704(t_263);
if (t_264) != 0 {
r_288 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_265 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_266 = v_88.f_0.clone();
t_267 = v_89.f_0.clone();
t_268 = t_230.f_0.clone();
t_269 = t_268.f_0.clone();
t_270 = __nm_bofu(((t_269) as u128));
t_271 = __nm_bdec(t_270);
t_272 = v_88.f_0.clone();
t_273 = v_90.f_0.clone();
t_274 = v_224.f_0.clone();
t_275 = __nm_cat(&*(t_274), &*(Arc::<str>::from("; the value would be lost")));
t_276 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_275));
t_277 = __nm_cat(&*(t_273), &*(t_276));
t_278 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_277));
t_279 = __nm_cat(&*(t_272), &*(t_278));
t_280 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_279));
t_281 = __nm_cat(&*(t_271), &*(t_280));
t_282 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_281));
t_283 = __nm_cat(&*(t_267), &*(t_282));
t_284 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_283));
t_285 = __nm_cat(&*(t_266), &*(t_284));
t_286 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_285));
t_287 = k_strata_kernel_intent_DomainError_new_996df661_u(t_265, t_286);
r_288 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_287)) };
}
r_449 = r_288;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_289 = __f0.clone();
t_290 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_291 = k_strata_kernel_types_Value_is_null_1f043704(t_290);
if (t_291) != 0 {
r_315 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_292 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_293 = v_88.f_0.clone();
t_294 = v_89.f_0.clone();
t_295 = t_230.f_0.clone();
t_296 = t_295.f_0.clone();
t_297 = __nm_bofu(((t_296) as u128));
t_298 = __nm_bdec(t_297);
t_299 = v_88.f_0.clone();
t_300 = v_90.f_0.clone();
t_301 = v_224.f_0.clone();
t_302 = __nm_cat(&*(t_301), &*(Arc::<str>::from("; the value would be lost")));
t_303 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_302));
t_304 = __nm_cat(&*(t_300), &*(t_303));
t_305 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_304));
t_306 = __nm_cat(&*(t_299), &*(t_305));
t_307 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_306));
t_308 = __nm_cat(&*(t_298), &*(t_307));
t_309 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_308));
t_310 = __nm_cat(&*(t_294), &*(t_309));
t_311 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_310));
t_312 = __nm_cat(&*(t_293), &*(t_311));
t_313 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_312));
t_314 = k_strata_kernel_intent_DomainError_new_996df661_u(t_292, t_313);
r_315 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_314)) };
}
r_449 = r_315;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_316 = __f0.clone();
t_317 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_318 = k_strata_kernel_types_Value_is_null_1f043704(t_317);
if (t_318) != 0 {
r_342 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_319 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_320 = v_88.f_0.clone();
t_321 = v_89.f_0.clone();
t_322 = t_230.f_0.clone();
t_323 = t_322.f_0.clone();
t_324 = __nm_bofu(((t_323) as u128));
t_325 = __nm_bdec(t_324);
t_326 = v_88.f_0.clone();
t_327 = v_90.f_0.clone();
t_328 = v_224.f_0.clone();
t_329 = __nm_cat(&*(t_328), &*(Arc::<str>::from("; the value would be lost")));
t_330 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_329));
t_331 = __nm_cat(&*(t_327), &*(t_330));
t_332 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_331));
t_333 = __nm_cat(&*(t_326), &*(t_332));
t_334 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_333));
t_335 = __nm_cat(&*(t_325), &*(t_334));
t_336 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_335));
t_337 = __nm_cat(&*(t_321), &*(t_336));
t_338 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_337));
t_339 = __nm_cat(&*(t_320), &*(t_338));
t_340 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_339));
t_341 = k_strata_kernel_intent_DomainError_new_996df661_u(t_319, t_340);
r_342 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_341)) };
}
r_449 = r_342;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_343 = __f0.clone();
t_344 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_345 = k_strata_kernel_types_Value_is_null_1f043704(t_344);
if (t_345) != 0 {
r_369 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_346 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_347 = v_88.f_0.clone();
t_348 = v_89.f_0.clone();
t_349 = t_230.f_0.clone();
t_350 = t_349.f_0.clone();
t_351 = __nm_bofu(((t_350) as u128));
t_352 = __nm_bdec(t_351);
t_353 = v_88.f_0.clone();
t_354 = v_90.f_0.clone();
t_355 = v_224.f_0.clone();
t_356 = __nm_cat(&*(t_355), &*(Arc::<str>::from("; the value would be lost")));
t_357 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_356));
t_358 = __nm_cat(&*(t_354), &*(t_357));
t_359 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_358));
t_360 = __nm_cat(&*(t_353), &*(t_359));
t_361 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_360));
t_362 = __nm_cat(&*(t_352), &*(t_361));
t_363 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_362));
t_364 = __nm_cat(&*(t_348), &*(t_363));
t_365 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_364));
t_366 = __nm_cat(&*(t_347), &*(t_365));
t_367 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_366));
t_368 = k_strata_kernel_intent_DomainError_new_996df661_u(t_346, t_367);
r_369 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_368)) };
}
r_449 = r_369;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_370 = __f0.clone();
t_371 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_372 = k_std_map_get_7dc84755_u(t_371, v_234.clone(), v_370.clone());
{ let __nm_s = t_372;
match &*__nm_s.v {
__nm_Tstd_Option_f5777061::C0 => {
t_373 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_374 = t_230.f_0.clone();
t_375 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230, v_89.clone());
t_376 = Tstd_Tuple2_28aefa8c { f_0: t_374, f_1: t_375 };
t_377 = k_std_map_insert_36b08cea_u(t_373, v_234, v_370, t_376);
r_421 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(t_377)) };
}
__nm_Tstd_Option_f5777061::C1(__f0) => {
v_378 = __f0.clone();
t_379 = v_378.f_1.clone();
t_380 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_381 = k_strata_types_Value_eq_f48447d0_u(t_379, t_380);
t_382 = ((t_381) ^ (1u8));
if (t_382) != 0 {
t_383 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_384 = v_88.f_0.clone();
t_385 = v_89.f_0.clone();
t_386 = v_378.f_0.clone();
t_387 = t_386.f_0.clone();
t_388 = __nm_bofu(((t_387) as u128));
t_389 = __nm_bdec(t_388);
t_390 = t_230.f_0.clone();
t_391 = t_390.f_0.clone();
t_392 = __nm_bofu(((t_391) as u128));
t_393 = __nm_bdec(t_392);
t_394 = v_88.f_0.clone();
t_395 = v_370.f_0.clone();
t_396 = __nm_bofu(((t_395) as u128));
t_397 = __nm_bdec(t_396);
t_398 = v_224.f_0.clone();
t_399 = v_224.f_0.clone();
t_400 = v_91.f_0.clone();
t_401 = __nm_cat(&*(t_400), &*(Arc::<str>::from(" holds one")));
t_402 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_401));
t_403 = __nm_cat(&*(t_399), &*(t_402));
t_404 = __nm_cat(&*(Arc::<str>::from(" with different values, and ")), &*(t_403));
t_405 = __nm_cat(&*(t_398), &*(t_404));
t_406 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_405));
t_407 = __nm_cat(&*(t_397), &*(t_406));
t_408 = __nm_cat(&*(Arc::<str>::from(" point at record ")), &*(t_407));
t_409 = __nm_cat(&*(t_394), &*(t_408));
t_410 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_409));
t_411 = __nm_cat(&*(t_393), &*(t_410));
t_412 = __nm_cat(&*(Arc::<str>::from(" and ")), &*(t_411));
t_413 = __nm_cat(&*(t_389), &*(t_412));
t_414 = __nm_cat(&*(Arc::<str>::from(": records ")), &*(t_413));
t_415 = __nm_cat(&*(t_385), &*(t_414));
t_416 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_415));
t_417 = __nm_cat(&*(t_384), &*(t_416));
t_418 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_417));
t_419 = k_strata_kernel_intent_DomainError_new_996df661_u(t_383, t_418);
r_420 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_419)) };
} else {
r_420 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
}
r_421 = r_420;
}
_ => {
__nm_trap();
}
}
}
r_449 = r_421;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_422 = __f0.clone();
t_423 = k_strata_kernel_state_Record_get_4ef205d7_u(t_230.clone(), v_89.clone());
t_424 = k_strata_kernel_types_Value_is_null_1f043704(t_423);
if (t_424) != 0 {
r_448 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C0(v_234)) };
} else {
t_425 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_426 = v_88.f_0.clone();
t_427 = v_89.f_0.clone();
t_428 = t_230.f_0.clone();
t_429 = t_428.f_0.clone();
t_430 = __nm_bofu(((t_429) as u128));
t_431 = __nm_bdec(t_430);
t_432 = v_88.f_0.clone();
t_433 = v_90.f_0.clone();
t_434 = v_224.f_0.clone();
t_435 = __nm_cat(&*(t_434), &*(Arc::<str>::from("; the value would be lost")));
t_436 = __nm_cat(&*(Arc::<str>::from(" points at no ")), &*(t_435));
t_437 = __nm_cat(&*(t_433), &*(t_436));
t_438 = __nm_cat(&*(Arc::<str>::from(" holds a value but ")), &*(t_437));
t_439 = __nm_cat(&*(t_432), &*(t_438));
t_440 = __nm_cat(&*(Arc::<str>::from(" of ")), &*(t_439));
t_441 = __nm_cat(&*(t_431), &*(t_440));
t_442 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_441));
t_443 = __nm_cat(&*(t_427), &*(t_442));
t_444 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_443));
t_445 = __nm_cat(&*(t_426), &*(t_444));
t_446 = __nm_cat(&*(Arc::<str>::from("move of ")), &*(t_445));
t_447 = k_strata_kernel_intent_DomainError_new_996df661_u(t_425, t_446);
r_448 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(t_447)) };
}
r_449 = r_448;
}
_ => {
__nm_trap();
}
}
}
r_451 = r_449;
}
__nm_Tstrata_types_Result_de2120fa::C1(__f0) => {
v_450 = __f0.clone();
r_451 = Tstrata_types_Result_de2120fa { v: Arc::new(__nm_Tstrata_types_Result_de2120fa::C1(v_450)) };
}
_ => {
__nm_trap();
}
}
}
t_229 = r_451;
t_231 = (t_231).wrapping_add(1u64);
}
{ let __nm_s = t_229;
match &*__nm_s.v {
__nm_Tstrata_types_Result_de2120fa::C0(__f0) => {
v_452 = __f0.clone();
t_453 = k_std_map_entries_5af3ba97(v_452);
t_454 = v_10;
t_456 = 0u64;
t_457 = (t_453.len() as u64);
'l_L_458: loop {
__nm_tick("strata.kernel.rewrite.plan_moves");
if ((((t_456) >= (t_457)) as u8)) != 0 {
break 'l_L_458;
} else {
}
t_455 = t_453[__nm_ix(t_456)].clone();
t_459 = t_455.f_1.clone();
t_460 = t_459.f_1.clone();
t_461 = k_strata_kernel_types_Value_is_null_1f043704(t_460);
if (t_461) != 0 {
r_479 = t_454;
} else {
t_462 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_463 = k_std_Tuple2_cmp_5f72b2af(t_462);
t_464 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_465 = (&*(t_463))(t_464);
t_466 = t_455.f_0.clone();
t_467 = Tstd_Tuple2_da862ef4 { f_0: v_224.clone(), f_1: t_466 };
t_468 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_469 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_470 = k_std_Tuple2_cmp_5f72b2af(t_469);
t_471 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_472 = (&*(t_470))(t_471);
t_473 = t_455.f_0.clone();
t_474 = Tstd_Tuple2_da862ef4 { f_0: v_224.clone(), f_1: t_473 };
t_475 = k_std_map_empty_4af37d18();
t_476 = k_std_map_get_or_94cb4c6c_u(t_472, t_454.clone(), t_474, t_475);
t_477 = t_459.f_1.clone();
t_478 = k_std_map_insert_a112722b_u(t_468, t_476, v_91.clone(), t_477);
r_479 = k_std_map_insert_9df93aa1_u(t_465, t_454, t_467, t_478);
}
t_454 = r_479;
t_456 = (t_456).wrapping_add(1u64);
}
r_481 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(t_454)) };
}
__nm_Tstrata_types_Result_de2120fa::C1(__f0) => {
v_480 = __f0.clone();
r_481 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(v_480)) };
}
_ => {
__nm_trap();
}
}
}
r_483 = r_481;
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_482 = __f0.clone();
r_483 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(v_482)) };
}
_ => {
__nm_trap();
}
}
}
r_484 = r_483;
}
_ => {
__nm_trap();
}
}
}
r_485 = r_484;
}
r_499 = r_485;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_486 = __f0.clone();
v_487 = __f1.clone();
v_488 = __f2.clone();
v_489 = __f3.clone();
v_490 = __f4.clone();
v_491 = __f5.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_492 = __f0.clone();
v_493 = __f1.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_494 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_495 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_496 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_497 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_498 = __f0.clone();
r_499 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C0(v_10)) };
}
_ => {
__nm_trap();
}
}
}
r_501 = r_499;
}
__nm_Tstrata_types_Result_eb1aed80::C1(__f0) => {
v_500 = __f0.clone();
r_501 = Tstrata_types_Result_eb1aed80 { v: Arc::new(__nm_Tstrata_types_Result_eb1aed80::C1(v_500)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_501;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_rewrite_plan_moves_853e1f6c_u_l_92(mut cp_168: Tstrata_types_ObjectTypeId, mut cp_170: Tstrata_types_FieldId, mut cp_172: Tstrata_types_FieldId, mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut v_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_99: Arc<str> = Arc::<str>::from("");
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_102: u8 = 0u8;
let mut v_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_108: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_109: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_110: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_111: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_112: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_113: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_114: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_115: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_116: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_117: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_118: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_119: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_120: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_121: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_122: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_123: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_124: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_125: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_128: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_129: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_130: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_131: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_132: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_133: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_134: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_135: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_136: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_137: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_138: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_139: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_141: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_142: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_145: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_146: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_149: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_151: u8 = 0u8;
let mut v_152: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_153: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_154: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_155: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_156: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_157: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut v_159: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_160: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_161: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_162: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_163: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_166: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_167: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_169: u8 = 0u8;
let mut t_171: u8 = 0u8;
let mut t_173: u8 = 0u8;
let mut t_174: u8 = 0u8;
let mut t_175: u8 = 0u8;
let mut t_176: u8 = 0u8;
let mut t_177: u8 = 0u8;
let mut t_178: u8 = 0u8;
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_180: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_181: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_182: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_183: u8 = 0u8;
let mut t_184: u8 = 0u8;
let mut t_185: u8 = 0u8;
let mut t_186: u8 = 0u8;
let mut t_187: u8 = 0u8;
let mut t_188: u8 = 0u8;
let mut v_189: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_190: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_191: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_192: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_193: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_194: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_195: u8 = 0u8;
let mut t_196: u8 = 0u8;
let mut t_197: u8 = 0u8;
let mut t_198: u8 = 0u8;
let mut v_199: Arc<str> = Arc::<str>::from("");
let mut v_200: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_201: Arc<str> = Arc::<str>::from("");
let mut v_202: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_203: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_204: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_205: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_206: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
v_100 = __f3.clone();
v_101 = __f4.clone();
v_102 = __f5.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_109 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_112 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_113 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_114 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_115 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_116 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_117 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_118 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_119 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_120 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_121 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_122 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_123 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_124 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_125 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_130 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_131 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_132 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_133 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_134 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_135 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_136 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_137 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_140 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_143 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_146 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_147 = __f0.clone();
v_148 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_149 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_152 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_153 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_154 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_155 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_156 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_157 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_158 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_159 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_160 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_161 = __f0.clone();
v_162 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_163 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_164 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
v_167 = __f2.clone();
t_169 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_165, cp_168);
t_171 = k_strata_types_FieldId_eq_929a38f5_u(v_166.clone(), cp_170.clone());
t_173 = k_strata_types_FieldId_eq_929a38f5_u(v_166, cp_172.clone());
t_174 = ((t_171) | (t_173));
t_175 = k_strata_types_FieldId_eq_929a38f5_u(v_167.clone(), cp_170);
t_176 = ((t_174) | (t_175));
t_177 = k_strata_types_FieldId_eq_929a38f5_u(v_167, cp_172);
t_178 = ((t_176) | (t_177));
r_206 = ((t_169) & (t_178));
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_179 = __f0.clone();
v_180 = __f1.clone();
v_181 = __f2.clone();
v_182 = __f3.clone();
t_183 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_179, cp_168);
t_184 = k_strata_types_FieldId_eq_929a38f5_u(v_180.clone(), cp_170);
t_185 = k_strata_types_FieldId_eq_929a38f5_u(v_180, cp_172.clone());
t_186 = ((t_184) | (t_185));
t_187 = k_strata_types_FieldId_eq_929a38f5_u(v_181, cp_172);
t_188 = ((t_186) | (t_187));
r_206 = ((t_183) & (t_188));
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_189 = __f0.clone();
v_190 = __f1.clone();
v_191 = __f2.clone();
v_192 = __f3.clone();
v_193 = __f4.clone();
v_194 = __f5.clone();
t_195 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_189, cp_168);
t_196 = k_strata_types_FieldId_eq_929a38f5_u(v_190.clone(), cp_170);
t_197 = k_strata_types_FieldId_eq_929a38f5_u(v_190, cp_172);
t_198 = ((t_196) | (t_197));
r_206 = ((t_195) & (t_198));
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_199 = __f0.clone();
v_200 = __f1.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_201 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_202 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_203 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_204 = __f0.clone();
r_206 = 0u8;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_205 = __f0.clone();
r_206 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_206;
}

pub fn k_strata_kernel_rules_Lookup_all_of_217610a1_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_6: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_7: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_8: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_10: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(a1.clone())) };
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = t_0.f_7.clone();
x_6 = k_std_map_get_c0f25c9a_u(t_4, t_5, a1);
{ let __nm_s = x_6;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_8 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_7 = __f0.clone();
r_8 = k_std_map_values_f3310c06(v_7);
}
_ => {
__nm_trap();
}
}
}
r_10 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(r_8)) };
} else {
t_9 = k_strata_kernel_rules_insufficient_f1fa08ec(x_1);
r_10 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_9)) };
}
return r_10;
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_FieldId, mut a3: Tstrata_types_Value) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_18: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_19: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_21: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_22: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_23: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(a1.clone(), a2.clone(), a3.clone())) };
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_2, x_1.clone());
if (t_3) != 0 {
t_18 = { let __c0 = a2; let __c1 = a3; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_4(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_20 = t_0.f_7.clone();
x_21 = k_std_map_get_c0f25c9a_u(t_19, t_20, a1);
{ let __nm_s = x_21;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_23 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_22 = __f0.clone();
r_23 = k_std_map_values_f3310c06(v_22);
}
_ => {
__nm_trap();
}
}
}
t_24 = k_std_array_filter_7cea53a3_u(t_18, r_23);
r_26 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_24)) };
} else {
t_25 = k_strata_kernel_rules_insufficient_f1fa08ec(x_1);
r_26 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_25)) };
}
return r_26;
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_14(mut cp_15: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_15);
}

pub fn k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_4(mut cp_5: Tstrata_types_FieldId, mut cp_7: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
let mut x_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_8: u8 = 0u8;
let mut v_9: i64 = 0i64;
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: i64 = 0i64;
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_17: u8 = 0u8;
x_6 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, cp_5);
{ let __nm_s = x_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_8 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_9 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_10 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_11 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_12 = __f0.clone();
r_17 = k_strata_types_Value_eq_f48447d0_u(x_6, cp_7);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_13 = __f0.clone();
t_16 = { let __c0 = cp_7; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_rules_Lookup_by_field_d16e860c_u_l_14(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
r_17 = k_std_array_any_8ead2542_u(t_16, v_13);
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_53439446) -> Tstrata_types_Result_ead41353 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_16: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_17: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_18: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_21: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C4(a1.clone(), a2.clone())) };
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_2, x_1.clone());
if (t_3) != 0 {
t_13 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_15 = t_0.f_7.clone();
x_16 = k_std_map_get_c0f25c9a_u(t_14, t_15, a1);
{ let __nm_s = x_16;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_18 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_17 = __f0.clone();
r_18 = k_std_map_values_f3310c06(v_17);
}
_ => {
__nm_trap();
}
}
}
t_19 = k_std_array_filter_7cea53a3_u(t_13, r_18);
r_21 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C0(t_19)) };
} else {
t_20 = k_strata_kernel_rules_insufficient_f1fa08ec(x_1);
r_21 = Tstrata_types_Result_ead41353 { v: Arc::new(__nm_Tstrata_types_Result_ead41353::C1(t_20)) };
}
return r_21;
}

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_4(mut cp_11: Tstd_Map_53439446, mut a0: Tstrata_types_Record) -> u8 {
let mut t_10: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_12: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_10 = { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_12 = k_std_map_entries_53c3aff2(cp_11);
return k_std_array_all_ed145705_u(t_10, t_12);
}

pub fn k_strata_kernel_rules_Lookup_by_fields_172f92bc_u_l_5(mut cp_6: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_7 = a0.f_0.clone();
t_8 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_6, t_7);
t_9 = a0.f_1.clone();
return k_strata_types_Value_eq_f48447d0_u(t_8, t_9);
}

pub fn k_strata_kernel_rules_Subject_stored_2b30de6e(mut a0: Tstrata_types_Record) -> Tstrata_kernel_rules_Subject {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_1: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0.clone())) };
t_1 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a0)) };
return Tstrata_kernel_rules_Subject { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_rules_Validation_fail_38a7897f_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstrata_kernel_rules_Validation {
let mut t_0: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_2: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_2 = Tstrata_kernel_rules_Failure { f_0: t_1, f_1: a1 };
t_3 = { let mut __t = t_0; let __v = t_2; __nm_push("strata.kernel.rules.Validation.fail", &mut __t, __v); __t };
return Tstrata_kernel_rules_Validation { f_1: t_3, ..a0 };
}

pub fn k_strata_kernel_rules_Validation_pass_d5a88897_u(mut a0: Tstrata_kernel_rules_Validation, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_kernel_rules_Validation {
let mut t_0: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = a0.f_0.clone();
t_1 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(a1, a2);
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.rules.Validation.pass", &mut __t, __v); __t };
return Tstrata_kernel_rules_Validation { f_0: t_2, ..a0 };
}

pub fn k_strata_kernel_rules_authorize_6067ffab_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_Principal, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_Action, mut a5: Tstrata_types_Resource, mut a6: Tstrata_kernel_rules_Subject, mut a7: Tstd_Option_af2ab5ca) -> Tstd_Tuple2_2c640bef {
let mut t_0: Tstd_Tuple3_77dd2460 = Tstd_Tuple3_77dd2460::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_rules_authorize_needing_68404312_u(a0, a1, a2, a3, a4, a5, a6, a7);
t_1 = t_0.f_0.clone();
t_2 = t_0.f_1.clone();
return Tstd_Tuple2_2c640bef { f_0: t_1, f_1: t_2 };
}

pub fn k_strata_kernel_rules_missing_error_4c4b271b_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_6699705b {
let mut t_0: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_3: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
t_0 = k_strata_kernel_expr_missing_d44c9965_u(a0, a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_3 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_rules_insufficient_f1fa08ec(v_1);
r_3 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_rules_validate_record_0aafab07_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_ObjectTypeDef, mut a3: Tstrata_types_Record, mut a4: Tstd_Option_f8e46209, mut a5: Tstrata_types_Principal, mut a6: Tstrata_types_Timestamp) -> Tstrata_types_Result_bdeb424f {
let mut x_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_2: Arc<str> = Arc::<str>::from("");
let mut x_3: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_4: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut x_5: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut x_10: Big = Big::default();
let mut t_11: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_17: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_18: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_19: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_29: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_31: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_32: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut v_37: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_47: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_50: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_51: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut v_55: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_57: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut x_61: Arc<str> = Arc::<str>::from("");
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_67: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut r_70: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut x_71: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Big = Big::default();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_85: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut t_88: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut x_100: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_101: u8 = 0u8;
let mut t_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_103: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_104: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_105: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_106: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_107: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut t_111: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_112: u8 = 0u8;
let mut t_113: u8 = 0u8;
let mut r_114: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_115: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_116: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_117: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut v_119: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_120: u8 = 0u8;
let mut t_121: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: Big = Big::default();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut r_131: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_132: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_134: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_135: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_136: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_137: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_138: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_139: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_140: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_141: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_142: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_143: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_144: u64 = 0u64;
let mut t_145: u64 = 0u64;
let mut v_147: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_149: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_150: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_151: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: u64 = 0u64;
let mut t_156: Big = Big::default();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_162: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: u64 = 0u64;
let mut t_167: Big = Big::default();
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_173: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_174: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_175: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_176: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_177: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_178: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_179: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_180: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_181: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_182: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_187: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_188: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_189: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_190: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_191: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_192: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_193: u64 = 0u64;
let mut t_194: u64 = 0u64;
let mut v_196: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_197: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_198: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_199: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_200: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_201: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_202: u64 = 0u64;
let mut t_203: u64 = 0u64;
let mut v_205: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_206: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_207: u8 = 0u8;
let mut t_208: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_209: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_210: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_211: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut r_212: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut v_213: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_214: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_215: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_216: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_217: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_218: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_219: u64 = 0u64;
let mut t_220: u64 = 0u64;
let mut t_222: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_223: u8 = 0u8;
let mut t_224: u8 = 0u8;
let mut r_225: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_226: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_227: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_228: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_229: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut v_234: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_235: u8 = 0u8;
let mut t_236: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_237: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_244: u64 = 0u64;
let mut t_245: Big = Big::default();
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Arc<str> = Arc::<str>::from("");
let mut t_250: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_251: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Arc<str> = Arc::<str>::from("");
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut r_258: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_259: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_260: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_261: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_262: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_263: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_264: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_265: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_266: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_267: u64 = 0u64;
let mut t_268: u64 = 0u64;
let mut v_270: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_271: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_272: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_273: u8 = 0u8;
let mut v_274: i64 = 0i64;
let mut v_275: Arc<str> = Arc::<str>::from("");
let mut x_276: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_277: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_278: u8 = 0u8;
let mut t_279: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_284: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut r_288: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_289: i64 = 0i64;
let mut v_290: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_291: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_292: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_293: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_294: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_295: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_296: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_297: Big = Big::default();
let mut t_298: Big = Big::default();
let mut t_299: u8 = 0u8;
let mut x_300: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_301: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_302: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_303: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_304: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_305: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_306: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_307: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_308: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut t_309: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_310: u64 = 0u64;
let mut t_311: u64 = 0u64;
let mut v_313: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_314: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_315: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut t_316: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Arc<str> = Arc::<str>::from("");
let mut t_319: Arc<str> = Arc::<str>::from("");
let mut x_320: Arc<str> = Arc::<str>::from("");
let mut v_321: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_322: u8 = 0u8;
let mut v_323: i64 = 0i64;
let mut v_324: Arc<str> = Arc::<str>::from("");
let mut v_325: i64 = 0i64;
let mut v_326: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_327: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_328: u8 = 0u8;
let mut t_329: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_337: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut r_340: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_341: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_342: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_343: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_344: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_345: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_346: Arc<str> = Arc::<str>::from("");
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut v_351: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_352: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_353: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_354: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_355: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut r_356: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_357: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_358: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
x_0 = a0.f_0.clone();
x_1 = a2.f_0.clone();
x_2 = x_1.f_0.clone();
x_3 = a2.f_2.clone();
x_4 = a2.f_3.clone();
x_5 = a3.f_6.clone();
x_6 = a3.f_0.clone();
t_7 = k_strata_kernel_json_str_types_Record_07f4e56f(a3.clone());
x_8 = __nm_bofu(((__nm_sblen(&*(t_7))) as u128));
x_9 = k_strata_kernel_limits_MAX_RECORD_BYTES_71423516(0u8);
x_10 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_11 = k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(a1, x_1.clone());
t_12 = k_strata_kernel_definitions_uniques_78652d1e(a2);
t_13 = k_std_map_values_e3472a93(x_3.clone());
t_14 = k_std_map_keys_4df52101(x_5);
t_15 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_16 = Arc::new(Vec::<Tstrata_kernel_rules_Failure>::new());
t_17 = Tstrata_kernel_rules_Validation { f_0: t_15, f_1: t_16 };
t_18 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_17)) };
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_19 = __f0.clone();
t_20 = __nm_blt(x_9.clone(), x_8.clone());
if (t_20) != 0 {
t_21 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_22 = __nm_cat(&*(Arc::<str>::from("limit:record:")), &*(x_2.clone()));
t_23 = __nm_bdec(x_8);
t_24 = __nm_bdec(x_9);
t_25 = __nm_cat(&*(Arc::<str>::from(" bytes is larger than the maximum of ")), &*(t_24));
t_26 = __nm_cat(&*(t_23), &*(t_25));
t_27 = __nm_cat(&*(Arc::<str>::from("a record of ")), &*(t_26));
t_28 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_19, t_21, t_22, t_27);
r_29 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_28)) };
} else {
r_29 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_19)) };
}
r_31 = r_29;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_30 = __f0.clone();
r_31 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_31;
t_34 = 0u64;
t_35 = (t_14.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_14[__nm_ix(t_34)].clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_37 = __f0.clone();
t_38 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_39 = k_std_map_has_e02d1ba1_u(t_38, x_3.clone(), t_33.clone());
t_40 = ((t_39) ^ (1u8));
if (t_40) != 0 {
t_41 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C5) };
t_42 = t_33.f_0.clone();
t_43 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_42));
t_44 = __nm_cat(&*(x_2.clone()), &*(t_43));
t_45 = __nm_cat(&*(Arc::<str>::from("field:")), &*(t_44));
t_46 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_37, t_41, t_45, Arc::<str>::from("no such field"));
r_47 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_46)) };
} else {
r_47 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_37)) };
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_48 = __f0.clone();
r_49 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_49;
t_34 = (t_34).wrapping_add(1u64);
}
t_50 = t_32;
t_52 = 0u64;
t_53 = (t_13.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_13[__nm_ix(t_52)].clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_55 = __f0.clone();
t_56 = t_51.f_0.clone();
x_57 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_56);
t_58 = t_51.f_0.clone();
t_59 = t_58.f_0.clone();
t_60 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_59));
x_61 = __nm_cat(&*(x_2.clone()), &*(t_60));
t_62 = k_strata_kernel_types_Value_is_null_1f043704(x_57.clone());
if (t_62) != 0 {
t_63 = t_51.f_3.clone();
if (t_63) != 0 {
t_64 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C10) };
t_65 = __nm_cat(&*(Arc::<str>::from("required:")), &*(x_61));
t_66 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_55, t_64, t_65, Arc::<str>::from("a value is required"));
r_67 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_66)) };
} else {
r_67 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_55)) };
}
r_188 = r_67;
} else {
t_68 = t_51.f_3.clone();
if (t_68) != 0 {
t_69 = __nm_cat(&*(Arc::<str>::from("required:")), &*(x_61.clone()));
r_70 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_55, t_69, Arc::<str>::from("present"));
} else {
r_70 = v_55;
}
x_71 = r_70;
t_72 = k_strata_kernel_limits_value_problem_5fb13762(x_57.clone());
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_73 = t_51.f_4.clone();
t_74 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_75 = k_strata_kernel_limits_encoded_len_e589fe17(x_57.clone());
t_76 = __nm_blt(t_74, t_75);
t_77 = ((t_73) & (t_76));
if (t_77) != 0 {
t_78 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_79 = __nm_cat(&*(Arc::<str>::from("limit:unique:")), &*(x_61));
t_80 = k_strata_kernel_limits_MAX_UNIQUE_BYTES_068b4933(0u8);
t_81 = __nm_bdec(t_80);
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(" bytes encoded")));
t_83 = __nm_cat(&*(Arc::<str>::from("a value in a unique field is at most ")), &*(t_82));
t_84 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_71, t_78, t_79, t_83);
r_182 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_84)) };
} else {
t_85 = t_51.f_2.clone();
t_86 = k_strata_kernel_types_FieldType_admits_1f78a871_u(t_85, x_57.clone());
t_87 = ((t_86) ^ (1u8));
if (t_87) != 0 {
t_88 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_89 = __nm_cat(&*(Arc::<str>::from("type:")), &*(x_61));
t_90 = t_51.f_2.clone();
t_91 = k_strata_kernel_types_FieldType_name_f8696b0f(t_90);
t_92 = k_strata_kernel_types_Value_kind_9a8444fc(x_57);
t_93 = __nm_cat(&*(Arc::<str>::from(", found ")), &*(t_92));
t_94 = __nm_cat(&*(t_91), &*(t_93));
t_95 = __nm_cat(&*(Arc::<str>::from("expected ")), &*(t_94));
t_96 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_71, t_88, t_89, t_95);
r_181 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_96)) };
} else {
t_97 = __nm_cat(&*(Arc::<str>::from("type:")), &*(x_61.clone()));
t_98 = t_51.f_2.clone();
t_99 = k_strata_kernel_types_FieldType_name_f8696b0f(t_98);
x_100 = k_strata_kernel_rules_Validation_pass_d5a88897_u(x_71, t_97, t_99);
t_101 = t_51.f_4.clone();
if (t_101) != 0 {
t_102 = t_51.f_0.clone();
t_103 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a0.clone(), x_1.clone(), t_102, x_57.clone());
{ let __nm_s = t_103;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_104 = __f0.clone();
t_105 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_106 = t_105;
t_108 = 0u64;
t_109 = (v_104.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = v_104[__nm_ix(t_108)].clone();
{ let __nm_s = t_106.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_111 = t_107.f_0.clone();
t_112 = k_strata_types_RecordId_eq_5262f089_u(t_111, x_6.clone());
t_113 = ((t_112) ^ (1u8));
if (t_113) != 0 {
r_114 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_107)) };
} else {
r_114 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
r_116 = r_114;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_115 = __f0.clone();
r_116 = t_106;
}
_ => {
__nm_trap();
}
}
}
t_106 = r_116;
t_108 = (t_108).wrapping_add(1u64);
}
x_117 = t_106;
{ let __nm_s = x_117;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_118 = __nm_cat(&*(Arc::<str>::from("unique:")), &*(x_61.clone()));
r_132 = k_strata_kernel_rules_Validation_pass_d5a88897_u(x_100, t_118, Arc::<str>::from("no other record has this value"));
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_119 = __f0.clone();
t_120 = k_strata_kernel_read_visible_a84b410e_u(x_0.clone(), a5.clone(), v_119.clone(), a6.clone());
if (t_120) != 0 {
t_121 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
t_122 = __nm_cat(&*(Arc::<str>::from("unique:")), &*(x_61.clone()));
t_123 = v_119.f_0.clone();
t_124 = t_123.f_0.clone();
t_125 = __nm_bofu(((t_124) as u128));
t_126 = __nm_bdec(t_125);
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(" already has this value")));
t_128 = __nm_cat(&*(Arc::<str>::from("record ")), &*(t_127));
r_131 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_100, t_121, t_122, t_128);
} else {
t_129 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
t_130 = __nm_cat(&*(Arc::<str>::from("unique:")), &*(x_61.clone()));
r_131 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_100, t_129, t_130, Arc::<str>::from("another record already has this value"));
}
r_132 = r_131;
}
_ => {
__nm_trap();
}
}
}
r_134 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(r_132)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_133 = __f0.clone();
r_134 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_133)) };
}
_ => {
__nm_trap();
}
}
}
r_135 = r_134;
} else {
r_135 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(x_100)) };
}
{ let __nm_s = r_135;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_136 = __f0.clone();
t_137 = t_51.f_2.clone();
t_138 = k_strata_kernel_types_FieldType_ref_target_01044950(t_137);
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_178 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_136)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_139 = __f0.clone();
t_140 = k_strata_kernel_types_refs_in_8ba8161a(x_57);
t_141 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_136)) };
t_142 = t_141;
t_144 = 0u64;
t_145 = (t_140.len() as u64);
'l_L_146: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = t_140[__nm_ix(t_144)].clone();
{ let __nm_s = t_142;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_147 = __f0.clone();
t_148 = v_139.f_0.clone();
t_149 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a0.clone(), t_148, t_143.clone());
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_150 = __f0.clone();
{ let __nm_s = v_150;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_151 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C13) };
t_152 = __nm_cat(&*(Arc::<str>::from("reference:")), &*(x_61.clone()));
t_153 = v_139.f_0.clone();
t_154 = t_153.f_0.clone();
t_155 = t_143.f_0.clone();
t_156 = __nm_bofu(((t_155) as u128));
t_157 = __nm_bdec(t_156);
t_158 = __nm_cat(&*(t_157), &*(Arc::<str>::from(" does not exist")));
t_159 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_158));
t_160 = __nm_cat(&*(t_154), &*(t_159));
t_161 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_147, t_151, t_152, t_160);
r_173 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_161)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_162 = __f0.clone();
t_163 = __nm_cat(&*(Arc::<str>::from("reference:")), &*(x_61.clone()));
t_164 = v_139.f_0.clone();
t_165 = t_164.f_0.clone();
t_166 = t_143.f_0.clone();
t_167 = __nm_bofu(((t_166) as u128));
t_168 = __nm_bdec(t_167);
t_169 = __nm_cat(&*(t_168), &*(Arc::<str>::from(" exists")));
t_170 = __nm_cat(&*(Arc::<str>::from(" ")), &*(t_169));
t_171 = __nm_cat(&*(t_165), &*(t_170));
t_172 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_147, t_163, t_171);
r_173 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_172)) };
}
_ => {
__nm_trap();
}
}
}
r_175 = r_173;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_174 = __f0.clone();
r_175 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_174)) };
}
_ => {
__nm_trap();
}
}
}
r_177 = r_175;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_176 = __f0.clone();
r_177 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_176)) };
}
_ => {
__nm_trap();
}
}
}
t_142 = r_177;
t_144 = (t_144).wrapping_add(1u64);
}
r_178 = t_142;
}
_ => {
__nm_trap();
}
}
}
r_180 = r_178;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_179 = __f0.clone();
r_180 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_179)) };
}
_ => {
__nm_trap();
}
}
}
r_181 = r_180;
}
r_182 = r_181;
}
r_187 = r_182;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_183 = __f0.clone();
t_184 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_185 = __nm_cat(&*(Arc::<str>::from("limit:")), &*(x_61));
t_186 = k_strata_kernel_rules_Validation_fail_38a7897f_u(x_71, t_184, t_185, v_183);
r_187 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_186)) };
}
_ => {
__nm_trap();
}
}
}
r_188 = r_187;
}
r_190 = r_188;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_189 = __f0.clone();
r_190 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_189)) };
}
_ => {
__nm_trap();
}
}
}
t_50 = r_190;
t_52 = (t_52).wrapping_add(1u64);
}
t_191 = t_50;
t_193 = 0u64;
t_194 = (t_12.len() as u64);
'l_L_195: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_193) >= (t_194)) as u8)) != 0 {
break 'l_L_195;
} else {
}
t_192 = t_12[__nm_ix(t_193)].clone();
{ let __nm_s = t_191;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_196 = __f0.clone();
t_197 = t_192.f_1.clone();
t_198 = k_std_map_empty_4af37d18();
t_199 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_198)) };
t_200 = t_199;
t_202 = 0u64;
t_203 = (t_197.len() as u64);
'l_L_204: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_202) >= (t_203)) as u8)) != 0 {
break 'l_L_204;
} else {
}
t_201 = t_197[__nm_ix(t_202)].clone();
{ let __nm_s = t_200;
match &*__nm_s.v {
__nm_Tstd_Option_d7450b5e::C0 => {
r_212 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C0) };
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_205 = __f0.clone();
t_206 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_201.clone());
t_207 = k_strata_kernel_types_Value_is_null_1f043704(t_206);
if (t_207) != 0 {
r_211 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C0) };
} else {
t_208 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_209 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_201.clone());
t_210 = k_std_map_insert_a112722b_u(t_208, v_205, t_201, t_209);
r_211 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_210)) };
}
r_212 = r_211;
}
_ => {
__nm_trap();
}
}
}
t_200 = r_212;
t_202 = (t_202).wrapping_add(1u64);
}
{ let __nm_s = t_200;
match &*__nm_s.v {
__nm_Tstd_Option_d7450b5e::C0 => {
r_262 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_196)) };
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_213 = __f0.clone();
t_214 = k_strata_kernel_rules_Lookup_by_fields_172f92bc_u(a0.clone(), x_1.clone(), v_213);
{ let __nm_s = t_214;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_215 = __f0.clone();
t_216 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_217 = t_216;
t_219 = 0u64;
t_220 = (v_215.len() as u64);
'l_L_221: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_219) >= (t_220)) as u8)) != 0 {
break 'l_L_221;
} else {
}
t_218 = v_215[__nm_ix(t_219)].clone();
{ let __nm_s = t_217.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_222 = t_218.f_0.clone();
t_223 = k_strata_types_RecordId_eq_5262f089_u(t_222, x_6.clone());
t_224 = ((t_223) ^ (1u8));
if (t_224) != 0 {
r_225 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_218)) };
} else {
r_225 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
r_227 = r_225;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_226 = __f0.clone();
r_227 = t_217;
}
_ => {
__nm_trap();
}
}
}
t_217 = r_227;
t_219 = (t_219).wrapping_add(1u64);
}
x_228 = t_217;
{ let __nm_s = x_228;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_229 = t_192.f_0.clone();
t_230 = t_229.f_0.clone();
t_231 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_230));
t_232 = __nm_cat(&*(x_2.clone()), &*(t_231));
t_233 = __nm_cat(&*(Arc::<str>::from("unique:")), &*(t_232));
r_259 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_196, t_233, Arc::<str>::from("no other record has these values"));
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_234 = __f0.clone();
t_235 = k_strata_kernel_read_visible_a84b410e_u(x_0.clone(), a5.clone(), v_234.clone(), a6.clone());
if (t_235) != 0 {
t_236 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
t_237 = t_192.f_0.clone();
t_238 = t_237.f_0.clone();
t_239 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_238));
t_240 = __nm_cat(&*(x_2.clone()), &*(t_239));
t_241 = __nm_cat(&*(Arc::<str>::from("unique:")), &*(t_240));
t_242 = t_192.f_2.clone();
t_243 = v_234.f_0.clone();
t_244 = t_243.f_0.clone();
t_245 = __nm_bofu(((t_244) as u128));
t_246 = __nm_bdec(t_245);
t_247 = __nm_cat(&*(t_246), &*(Arc::<str>::from(" already has these values")));
t_248 = __nm_cat(&*(Arc::<str>::from(": record ")), &*(t_247));
t_249 = __nm_cat(&*(t_242), &*(t_248));
r_258 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_196, t_236, t_241, t_249);
} else {
t_250 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
t_251 = t_192.f_0.clone();
t_252 = t_251.f_0.clone();
t_253 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_252));
t_254 = __nm_cat(&*(x_2.clone()), &*(t_253));
t_255 = __nm_cat(&*(Arc::<str>::from("unique:")), &*(t_254));
t_256 = t_192.f_2.clone();
t_257 = __nm_cat(&*(t_256), &*(Arc::<str>::from(": another record already has these values")));
r_258 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_196, t_250, t_255, t_257);
}
r_259 = r_258;
}
_ => {
__nm_trap();
}
}
}
r_261 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(r_259)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_260 = __f0.clone();
r_261 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_260)) };
}
_ => {
__nm_trap();
}
}
}
r_262 = r_261;
}
_ => {
__nm_trap();
}
}
}
r_264 = r_262;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_263 = __f0.clone();
r_264 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_263)) };
}
_ => {
__nm_trap();
}
}
}
t_191 = r_264;
t_193 = (t_193).wrapping_add(1u64);
}
t_265 = t_191;
t_267 = 0u64;
t_268 = (t_11.len() as u64);
'l_L_269: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_267) >= (t_268)) as u8)) != 0 {
break 'l_L_269;
} else {
}
t_266 = t_11[__nm_ix(t_267)].clone();
{ let __nm_s = t_265;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_270 = __f0.clone();
t_271 = t_266.f_2.clone();
t_272 = k_strata_kernel_state_Record_get_4ef205d7_u(a3.clone(), t_271);
{ let __nm_s = t_272;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_292 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_270)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_273 = __f0.clone();
r_292 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_270)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_274 = __f0.clone();
r_292 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_270)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_275 = __f0.clone();
x_276 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(t_266.clone());
t_277 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_278 = k_std_set_has_d3ea80de_u(t_277, x_276, v_275.clone());
if (t_278) != 0 {
t_279 = t_266.f_0.clone();
t_280 = t_279.f_0.clone();
t_281 = __nm_cat(&*(Arc::<str>::from("workflow_state:")), &*(t_280));
t_282 = __nm_cat(&*(v_275), &*(Arc::<str>::from(" is a state")));
r_288 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_270, t_281, t_282);
} else {
t_283 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C15) };
t_284 = t_266.f_0.clone();
t_285 = t_284.f_0.clone();
t_286 = __nm_cat(&*(Arc::<str>::from("workflow_state:")), &*(t_285));
t_287 = __nm_cat(&*(v_275), &*(Arc::<str>::from(" is not a state")));
r_288 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_270, t_283, t_286, t_287);
}
r_292 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(r_288)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_289 = __f0.clone();
r_292 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_270)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_290 = __f0.clone();
r_292 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_270)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_291 = __f0.clone();
r_292 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_270)) };
}
_ => {
__nm_trap();
}
}
}
r_294 = r_292;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_293 = __f0.clone();
r_294 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_293)) };
}
_ => {
__nm_trap();
}
}
}
t_265 = r_294;
t_267 = (t_267).wrapping_add(1u64);
}
{ let __nm_s = t_265;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_295 = __f0.clone();
t_296 = v_295.f_1.clone();
t_297 = __nm_bofu((((t_296.len() as u64)) as u128));
t_298 = Big::S(0i64);
t_299 = __nm_beq(t_297, t_298);
if (t_299) != 0 {
x_300 = k_strata_kernel_rules_roles_of_b70b3808_u(x_0, a5.clone());
t_301 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a3.clone())) };
t_302 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(a3)) };
t_303 = k_std_map_empty_a5915e25();
t_304 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_305 = Tstrata_kernel_expr_Env { f_0: t_301, f_1: a4, f_2: t_302, f_3: t_303, f_4: a6, f_5: a5, f_6: x_300, f_7: t_304 };
t_306 = k_std_map_values_8ee93d36(x_4);
t_307 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_295)) };
t_308 = t_307;
t_310 = 0u64;
t_311 = (t_306.len() as u64);
'l_L_312: loop {
__nm_tick("strata.kernel.rules.validate_record");
if ((((t_310) >= (t_311)) as u8)) != 0 {
break 'l_L_312;
} else {
}
t_309 = t_306[__nm_ix(t_310)].clone();
{ let __nm_s = t_308;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_313 = __f0.clone();
t_314 = t_309.f_1.clone();
x_315 = k_strata_kernel_expr_eval_1a19cd7b_u(t_314, x_305.clone());
t_316 = t_309.f_0.clone();
t_317 = t_316.f_0.clone();
t_318 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_317));
t_319 = __nm_cat(&*(x_2.clone()), &*(t_318));
x_320 = __nm_cat(&*(Arc::<str>::from("constraint:")), &*(t_319));
{ let __nm_s = x_315;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_321 = __f0.clone();
{ let __nm_s = v_321;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_328 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_322 = __f0.clone();
r_328 = ((v_322) ^ (1u8));
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_323 = __f0.clone();
r_328 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_324 = __f0.clone();
r_328 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_325 = __f0.clone();
r_328 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_326 = __f0.clone();
r_328 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_327 = __f0.clone();
r_328 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_328) != 0 {
t_329 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_330 = t_309.f_2.clone();
t_331 = t_309.f_1.clone();
t_332 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_331);
t_333 = __nm_cat(&*(t_332), &*(Arc::<str>::from("]")));
t_334 = __nm_cat(&*(Arc::<str>::from(" [")), &*(t_333));
t_335 = __nm_cat(&*(t_330), &*(t_334));
t_336 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_313, t_329, x_320, t_335);
r_340 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_336)) };
} else {
t_337 = t_309.f_1.clone();
t_338 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_337);
t_339 = k_strata_kernel_rules_Validation_pass_d5a88897_u(v_313, x_320, t_338);
r_340 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_339)) };
}
r_353 = r_340;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_341 = __f0.clone();
t_342 = t_309.f_1.clone();
t_343 = k_strata_kernel_rules_missing_error_4c4b271b_u(t_342, x_305.clone());
{ let __nm_s = t_343;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_344 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_345 = t_309.f_1.clone();
t_346 = k_strata_kernel_model_core_tenant_rule_lan_cbbcadb8(t_345);
t_347 = v_341.f_0.clone();
t_348 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_347));
t_349 = __nm_cat(&*(t_346), &*(t_348));
t_350 = k_strata_kernel_rules_Validation_fail_38a7897f_u(v_313, t_344, x_320, t_349);
r_352 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(t_350)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_351 = __f0.clone();
r_352 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_351)) };
}
_ => {
__nm_trap();
}
}
}
r_353 = r_352;
}
_ => {
__nm_trap();
}
}
}
r_355 = r_353;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_354 = __f0.clone();
r_355 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_354)) };
}
_ => {
__nm_trap();
}
}
}
t_308 = r_355;
t_310 = (t_310).wrapping_add(1u64);
}
r_356 = t_308;
} else {
r_356 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C0(v_295)) };
}
r_358 = r_356;
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_357 = __f0.clone();
r_358 = Tstrata_types_Result_bdeb424f { v: Arc::new(__nm_Tstrata_types_Result_bdeb424f::C1(v_357)) };
}
_ => {
__nm_trap();
}
}
}
return r_358;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut x_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Big = Big::default();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut x_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Big = Big::default();
let mut t_21: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_25: Big = Big::default();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Big = Big::default();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut x_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Big = Big::default();
let mut t_36: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Big = Big::default();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut x_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_58: u32 = 0u32;
let mut t_59: u8 = 0u8;
let mut t_60: u32 = 0u32;
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: u32 = 0u32;
let mut t_68: Big = Big::default();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut x_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_75: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut v_77: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut t_78: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_79: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_86: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_87: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_88: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_89: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_90: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_91: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_92: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut r_98: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut r_99: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut v_100: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_101: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut r_102: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut x_103: Tstd_Option_5cf8fb16 = Tstd_Option_5cf8fb16::__nm_zero();
let mut v_104: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut t_105: u8 = 0u8;
let mut t_106: u8 = 0u8;
let mut t_107: u8 = 0u8;
let mut r_108: u8 = 0u8;
let mut t_109: u8 = 0u8;
let mut t_110: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut x_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_121: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_123: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_124: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: u8 = 0u8;
let mut t_127: u8 = 0u8;
let mut t_128: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut x_135: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_137: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_138: u32 = 0u32;
let mut t_139: u8 = 0u8;
let mut t_140: u32 = 0u32;
let mut t_141: u32 = 0u32;
let mut t_142: u8 = 0u8;
let mut t_143: u8 = 0u8;
let mut t_144: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: u32 = 0u32;
let mut t_149: Big = Big::default();
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut x_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_153: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_154: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_155: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_156: Big = Big::default();
let mut t_157: Big = Big::default();
let mut t_158: u8 = 0u8;
let mut t_159: u8 = 0u8;
let mut t_160: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_161: u32 = 0u32;
let mut r_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_165: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut r_166: u8 = 0u8;
let mut t_167: u8 = 0u8;
let mut t_168: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut x_172: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_173: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_174: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_175: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_176: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_177: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_178: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_179: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_180: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_181: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_182: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_183: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_184: u64 = 0u64;
let mut t_185: u64 = 0u64;
let mut t_187: Big = Big::default();
let mut t_188: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_189: Big = Big::default();
let mut t_190: u8 = 0u8;
let mut t_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_196: Big = Big::default();
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Big = Big::default();
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut x_203: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_204: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_205: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_206: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_207: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_208: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_209: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_210: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_211: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_212: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_213: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_214: u64 = 0u64;
let mut t_215: u64 = 0u64;
let mut t_217: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut x_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_224: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_225: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_226: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_227: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_228: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_229: u8 = 0u8;
let mut t_230: u8 = 0u8;
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Arc<str> = Arc::<str>::from("");
let mut x_235: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_236: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_237: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_238: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_239: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_240: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_241: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_242: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_243: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_244: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_245: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_246: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_247: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_248: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_249: u64 = 0u64;
let mut v_250: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_251: u8 = 0u8;
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut x_253: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_254: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_255: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_256: u8 = 0u8;
let mut t_257: Arc<str> = Arc::<str>::from("");
let mut x_258: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_259: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_260: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_261: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_262: u64 = 0u64;
let mut v_263: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_264: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_265: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_266: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_267: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_268: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_269: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_270: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_271: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_272: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_273: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_274: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut x_278: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_279: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_280: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_281: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_282: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_283: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_284: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_285: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_286: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_287: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_288: u8 = 0u8;
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut x_293: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_294: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_295: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_296: Arc<str> = Arc::<str>::from("");
let mut t_297: Arc<str> = Arc::<str>::from("");
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut x_299: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_300: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_301: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_302: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_303: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_304: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_305: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_306: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_307: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_308: Arc<Vec<Tstrata_types_ConstraintDef>> = Arc::new(Vec::new());
let mut t_309: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_310: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_311: u64 = 0u64;
let mut t_312: u64 = 0u64;
let mut t_314: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_315: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_316: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_317: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_318: u8 = 0u8;
let mut t_319: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_320: Arc<str> = Arc::<str>::from("");
let mut t_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_323: Arc<str> = Arc::<str>::from("");
let mut t_324: Arc<str> = Arc::<str>::from("");
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut t_328: Arc<str> = Arc::<str>::from("");
let mut x_329: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_330: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_331: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_332: Arc<str> = Arc::<str>::from("");
let mut t_333: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut x_341: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_342: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_343: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_344: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_345: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_346: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_347: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut r_348: u8 = 0u8;
let mut t_353: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>);
let mut t_354: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_355: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_356: u8 = 0u8;
let mut t_357: u8 = 0u8;
let mut t_358: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_359: Arc<str> = Arc::<str>::from("");
let mut t_360: Arc<str> = Arc::<str>::from("");
let mut x_361: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_362: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_363: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_364: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_365: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_366: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut v_367: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_368: Arc<Vec<Tstd_Tuple2_d72919e0>> = Arc::new(Vec::new());
let mut t_369: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_370: Tstd_Tuple2_d72919e0 = Tstd_Tuple2_d72919e0::__nm_zero();
let mut t_371: u64 = 0u64;
let mut t_372: u64 = 0u64;
let mut t_374: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_375: Arc<str> = Arc::<str>::from("");
let mut x_376: Arc<str> = Arc::<str>::from("");
let mut t_377: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_378: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_379: u8 = 0u8;
let mut t_380: u8 = 0u8;
let mut t_381: Arc<str> = Arc::<str>::from("");
let mut x_382: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_383: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_384: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_385: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_386: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_387: u8 = 0u8;
let mut t_388: Arc<str> = Arc::<str>::from("");
let mut x_389: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_390: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_391: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_392: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_393: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_394: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_395: u64 = 0u64;
let mut t_396: u64 = 0u64;
let mut v_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Arc<str> = Arc::<str>::from("");
let mut t_400: Big = Big::default();
let mut t_401: Big = Big::default();
let mut t_402: u8 = 0u8;
let mut t_403: Arc<str> = Arc::<str>::from("");
let mut x_404: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_405: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_406: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Arc<str> = Arc::<str>::from("");
let mut x_410: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_411: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_412: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_413: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_414: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_415: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_416: Tstd_Set_ce3f58bf = Tstd_Set_ce3f58bf::__nm_zero();
let mut t_417: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_418: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_419: u8 = 0u8;
let mut t_420: u8 = 0u8;
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Arc<str> = Arc::<str>::from("");
let mut t_423: Arc<str> = Arc::<str>::from("");
let mut x_424: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_425: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_426: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_427: Big = Big::default();
let mut t_428: Big = Big::default();
let mut t_429: u8 = 0u8;
let mut t_430: Arc<str> = Arc::<str>::from("");
let mut t_431: Arc<str> = Arc::<str>::from("");
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut x_434: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_435: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_436: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_437: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_438: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_439: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_440: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_441: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_442: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_443: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_444: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_445: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_446: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_447: u64 = 0u64;
let mut t_448: u64 = 0u64;
let mut t_450: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut t_451: Arc<str> = Arc::<str>::from("");
let mut x_452: Arc<str> = Arc::<str>::from("");
let mut t_453: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_454: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_455: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_456: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_457: u64 = 0u64;
let mut t_458: u64 = 0u64;
let mut t_460: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_461: u8 = 0u8;
let mut t_462: u8 = 0u8;
let mut t_463: Arc<str> = Arc::<str>::from("");
let mut t_464: Arc<str> = Arc::<str>::from("");
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut x_466: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_467: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_468: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_469: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_470: u8 = 0u8;
let mut t_471: Arc<str> = Arc::<str>::from("");
let mut x_472: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_473: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_474: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_475: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_476: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_477: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_478: Arc<Vec<Tstrata_types_InvitationDef>> = Arc::new(Vec::new());
let mut t_479: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_480: Tstrata_types_InvitationDef = Tstrata_types_InvitationDef::__nm_zero();
let mut t_481: u64 = 0u64;
let mut t_482: u64 = 0u64;
let mut t_484: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_485: Arc<str> = Arc::<str>::from("");
let mut x_486: Arc<str> = Arc::<str>::from("");
let mut t_487: Arc<str> = Arc::<str>::from("");
let mut t_488: Big = Big::default();
let mut t_489: Big = Big::default();
let mut t_490: u8 = 0u8;
let mut t_491: Arc<str> = Arc::<str>::from("");
let mut x_492: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_493: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_494: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_495: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_496: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_497: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_498: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_499: u64 = 0u64;
let mut t_500: u64 = 0u64;
let mut t_502: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_503: u8 = 0u8;
let mut t_504: u8 = 0u8;
let mut t_505: Arc<str> = Arc::<str>::from("");
let mut t_506: Arc<str> = Arc::<str>::from("");
let mut t_507: Arc<str> = Arc::<str>::from("");
let mut x_508: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_509: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_510: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_511: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_512: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_513: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_514: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_515: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_516: Arc<Vec<Tstrata_types_PolicyDef>> = Arc::new(Vec::new());
let mut t_517: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_518: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_519: u64 = 0u64;
let mut t_520: u64 = 0u64;
let mut t_522: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_523: Arc<str> = Arc::<str>::from("");
let mut x_524: Arc<str> = Arc::<str>::from("");
let mut t_525: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_526: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_527: u8 = 0u8;
let mut t_528: u8 = 0u8;
let mut t_529: Arc<str> = Arc::<str>::from("");
let mut t_530: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_531: Arc<str> = Arc::<str>::from("");
let mut t_532: Arc<str> = Arc::<str>::from("");
let mut x_533: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_534: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_535: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_536: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_537: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_538: u8 = 0u8;
let mut t_539: Arc<str> = Arc::<str>::from("");
let mut x_540: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_541: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_542: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_543: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_544: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_545: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_546: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_547: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_548: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_549: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_550: Tstd_Option_2433a560 = Tstd_Option_2433a560::__nm_zero();
let mut v_551: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut t_552: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_553: Tstd_Option_2433a560 = Tstd_Option_2433a560::__nm_zero();
let mut x_554: Tstd_Option_2433a560 = Tstd_Option_2433a560::__nm_zero();
let mut t_555: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_556: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_557: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_558: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_559: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_560: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_561: u8 = 0u8;
let mut t_562: Arc<str> = Arc::<str>::from("");
let mut t_563: Arc<str> = Arc::<str>::from("");
let mut t_564: Arc<str> = Arc::<str>::from("");
let mut x_565: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_566: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_567: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_568: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_569: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_570: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_571: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_572: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_573: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_574: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_575: u8 = 0u8;
let mut x_576: u8 = 0u8;
let mut t_577: Tstd_Set_52c34521 = Tstd_Set_52c34521::__nm_zero();
let mut t_578: Arc<Vec<Tstrata_types_Action>> = Arc::new(Vec::new());
let mut t_579: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_580: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_581: u64 = 0u64;
let mut t_582: u64 = 0u64;
let mut r_584: u8 = 0u8;
let mut t_585: u8 = 0u8;
let mut t_586: u8 = 0u8;
let mut t_587: Arc<str> = Arc::<str>::from("");
let mut t_588: Arc<str> = Arc::<str>::from("");
let mut t_589: Arc<str> = Arc::<str>::from("");
let mut t_590: Arc<str> = Arc::<str>::from("");
let mut x_591: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_592: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_593: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_594: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_595: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_596: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_597: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_598: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_599: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_600: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_601: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_602: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut v_603: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_604: Tstd_Option_1e37c2cf = Tstd_Option_1e37c2cf::__nm_zero();
let mut r_605: u8 = 0u8;
let mut t_606: u8 = 0u8;
let mut t_607: u8 = 0u8;
let mut t_608: Arc<str> = Arc::<str>::from("");
let mut x_609: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_610: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_611: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_612: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_613: Arc<str> = Arc::<str>::from("");
let mut t_614: Arc<str> = Arc::<str>::from("");
let mut t_615: Arc<str> = Arc::<str>::from("");
let mut x_616: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_617: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_618: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_619: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_620: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_621: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_622: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_623: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_624: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_625: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_626: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_627: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_628: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_629: u64 = 0u64;
let mut t_630: u64 = 0u64;
let mut t_632: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_633: Arc<str> = Arc::<str>::from("");
let mut x_634: Arc<str> = Arc::<str>::from("");
let mut t_635: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_636: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_637: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_638: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_639: Arc<str> = Arc::<str>::from("");
let mut t_640: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_641: Arc<str> = Arc::<str>::from("");
let mut t_642: Arc<str> = Arc::<str>::from("");
let mut x_643: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_644: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_645: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_646: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_647: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_648: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_649: Arc<str> = Arc::<str>::from("");
let mut t_650: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_651: Arc<str> = Arc::<str>::from("");
let mut t_652: Arc<str> = Arc::<str>::from("");
let mut x_653: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_654: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_655: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_656: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_657: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_658: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_659: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_660: u64 = 0u64;
let mut v_661: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_662: u8 = 0u8;
let mut t_663: Arc<str> = Arc::<str>::from("");
let mut t_664: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_665: Arc<str> = Arc::<str>::from("");
let mut t_666: Arc<str> = Arc::<str>::from("");
let mut t_667: Arc<str> = Arc::<str>::from("");
let mut x_668: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_669: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_670: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_671: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_672: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_673: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_674: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_675: Big = Big::default();
let mut t_676: Big = Big::default();
let mut t_677: u8 = 0u8;
let mut t_678: Arc<str> = Arc::<str>::from("");
let mut x_679: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_680: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_681: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_682: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_683: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_684: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_685: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_686: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_687: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_688: u64 = 0u64;
let mut t_689: u64 = 0u64;
let mut t_691: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_692: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_693: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_694: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_695: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_696: Arc<str> = Arc::<str>::from("");
let mut t_697: Arc<str> = Arc::<str>::from("");
let mut t_698: Arc<str> = Arc::<str>::from("");
let mut t_699: Arc<str> = Arc::<str>::from("");
let mut t_700: Arc<str> = Arc::<str>::from("");
let mut t_701: Arc<str> = Arc::<str>::from("");
let mut x_702: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_703: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_704: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_705: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_706: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_707: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_708: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_709: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_710: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_711: u64 = 0u64;
let mut t_712: u64 = 0u64;
let mut t_714: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_715: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_716: u8 = 0u8;
let mut t_717: u8 = 0u8;
let mut t_718: Arc<str> = Arc::<str>::from("");
let mut t_719: Arc<str> = Arc::<str>::from("");
let mut t_720: Arc<str> = Arc::<str>::from("");
let mut t_721: Arc<str> = Arc::<str>::from("");
let mut t_722: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_723: Arc<str> = Arc::<str>::from("");
let mut t_724: Arc<str> = Arc::<str>::from("");
let mut x_725: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_726: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_727: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_728: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_729: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_730: u8 = 0u8;
let mut t_743: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>);
let mut t_744: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_745: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_746: u8 = 0u8;
let mut t_747: Arc<str> = Arc::<str>::from("");
let mut t_748: Arc<str> = Arc::<str>::from("");
let mut t_749: Arc<str> = Arc::<str>::from("");
let mut t_750: Arc<str> = Arc::<str>::from("");
let mut t_751: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_752: Arc<str> = Arc::<str>::from("");
let mut t_753: Arc<str> = Arc::<str>::from("");
let mut t_754: Arc<str> = Arc::<str>::from("");
let mut t_755: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_756: Arc<str> = Arc::<str>::from("");
let mut t_757: Arc<str> = Arc::<str>::from("");
let mut t_758: Arc<str> = Arc::<str>::from("");
let mut x_759: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_760: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_761: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_762: u8 = 0u8;
let mut v_763: i64 = 0i64;
let mut v_764: Arc<str> = Arc::<str>::from("");
let mut v_765: i64 = 0i64;
let mut v_766: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_767: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_768: u8 = 0u8;
let mut v_769: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_770: Arc<str> = Arc::<str>::from("");
let mut v_771: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_772: Arc<str> = Arc::<str>::from("");
let mut v_773: Arc<str> = Arc::<str>::from("");
let mut v_774: Arc<str> = Arc::<str>::from("");
let mut v_775: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_776: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_777: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_778: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_779: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_780: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_781: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_782: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_783: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_784: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_785: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_786: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_787: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_788: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_789: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_790: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_791: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_792: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_793: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_794: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_795: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_796: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_797: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_798: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_799: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_800: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_801: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_802: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_803: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_804: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_805: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_806: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_807: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_808: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_809: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_810: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_811: u8 = 0u8;
let mut t_812: u8 = 0u8;
let mut t_813: u8 = 0u8;
let mut t_814: Arc<str> = Arc::<str>::from("");
let mut t_815: Arc<str> = Arc::<str>::from("");
let mut t_816: Arc<str> = Arc::<str>::from("");
let mut t_817: Arc<str> = Arc::<str>::from("");
let mut t_818: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_819: Arc<str> = Arc::<str>::from("");
let mut t_820: Arc<str> = Arc::<str>::from("");
let mut t_821: Arc<str> = Arc::<str>::from("");
let mut x_822: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_823: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_824: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_825: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_826: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_827: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_828: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_829: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_830: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_831: Arc<str> = Arc::<str>::from("");
let mut t_832: Arc<str> = Arc::<str>::from("");
let mut t_833: Arc<str> = Arc::<str>::from("");
let mut t_834: Arc<str> = Arc::<str>::from("");
let mut t_835: Arc<str> = Arc::<str>::from("");
let mut t_836: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_837: Arc<str> = Arc::<str>::from("");
let mut t_838: Arc<str> = Arc::<str>::from("");
let mut t_839: Arc<str> = Arc::<str>::from("");
let mut t_840: Arc<str> = Arc::<str>::from("");
let mut x_841: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_842: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_843: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_844: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_845: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_846: u8 = 0u8;
let mut v_847: i64 = 0i64;
let mut v_848: Arc<str> = Arc::<str>::from("");
let mut t_849: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_850: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_851: u8 = 0u8;
let mut t_852: u8 = 0u8;
let mut t_853: Arc<str> = Arc::<str>::from("");
let mut t_854: Arc<str> = Arc::<str>::from("");
let mut t_855: Arc<str> = Arc::<str>::from("");
let mut t_856: Arc<str> = Arc::<str>::from("");
let mut t_857: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_858: Arc<str> = Arc::<str>::from("");
let mut t_859: Arc<str> = Arc::<str>::from("");
let mut t_860: Arc<str> = Arc::<str>::from("");
let mut t_861: Arc<str> = Arc::<str>::from("");
let mut t_862: Arc<str> = Arc::<str>::from("");
let mut t_863: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_864: Arc<str> = Arc::<str>::from("");
let mut t_865: Arc<str> = Arc::<str>::from("");
let mut x_866: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_867: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_868: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_869: i64 = 0i64;
let mut v_870: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_871: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_872: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_873: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_874: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_875: Arc<str> = Arc::<str>::from("");
let mut v_876: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_877: Arc<str> = Arc::<str>::from("");
let mut v_878: Arc<str> = Arc::<str>::from("");
let mut v_879: Arc<str> = Arc::<str>::from("");
let mut v_880: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_881: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_882: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_883: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_884: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_885: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_886: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_887: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_888: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_889: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_890: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_891: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_892: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_893: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_894: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_895: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_896: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_897: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_898: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_899: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_900: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_901: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_902: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_903: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_904: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_905: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_906: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_907: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_908: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_909: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_910: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_911: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_912: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_913: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_914: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_915: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_916: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_917: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_918: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_919: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_920: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_921: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_922: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_923: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_924: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_925: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_926: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_927: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_928: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_929: Arc<Vec<Tstrata_types_QueryDef>> = Arc::new(Vec::new());
let mut t_930: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_931: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_932: u64 = 0u64;
let mut t_933: u64 = 0u64;
let mut t_935: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_936: Arc<str> = Arc::<str>::from("");
let mut x_937: Arc<str> = Arc::<str>::from("");
let mut t_938: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_939: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_940: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_941: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_942: Arc<str> = Arc::<str>::from("");
let mut t_943: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_944: Arc<str> = Arc::<str>::from("");
let mut t_945: Arc<str> = Arc::<str>::from("");
let mut x_946: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_947: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_948: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_949: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_950: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_951: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_952: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_953: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_954: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_955: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_956: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_957: Arc<str> = Arc::<str>::from("");
let mut t_958: Arc<str> = Arc::<str>::from("");
let mut t_959: Arc<str> = Arc::<str>::from("");
let mut x_960: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_961: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_962: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_963: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_964: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_965: Arc<Vec<Tstrata_types_OrderKey>> = Arc::new(Vec::new());
let mut t_966: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_967: Tstrata_types_OrderKey = Tstrata_types_OrderKey::__nm_zero();
let mut t_968: u64 = 0u64;
let mut t_969: u64 = 0u64;
let mut t_971: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_972: Arc<str> = Arc::<str>::from("");
let mut x_973: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_974: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_975: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_976: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut v_977: Arc<str> = Arc::<str>::from("");
let mut t_978: Arc<str> = Arc::<str>::from("");
let mut t_979: Arc<str> = Arc::<str>::from("");
let mut x_980: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_981: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_982: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_983: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_984: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_985: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_986: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_987: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_988: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_989: Arc<Vec<Tstrata_types_ViewDef>> = Arc::new(Vec::new());
let mut t_990: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_991: Tstd_Tuple2_ef805bd5 = Tstd_Tuple2_ef805bd5::__nm_zero();
let mut t_992: Tstd_Tuple2_ef805bd5 = Tstd_Tuple2_ef805bd5::__nm_zero();
let mut t_993: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_994: u64 = 0u64;
let mut t_995: u64 = 0u64;
let mut t_997: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_998: Arc<str> = Arc::<str>::from("");
let mut x_999: Arc<str> = Arc::<str>::from("");
let mut t_1000: Arc<str> = Arc::<str>::from("");
let mut t_1001: u8 = 0u8;
let mut t_1002: u8 = 0u8;
let mut t_1003: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1004: Arc<str> = Arc::<str>::from("");
let mut x_1005: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1006: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1007: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1008: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1009: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1010: Arc<str> = Arc::<str>::from("");
let mut t_1011: u8 = 0u8;
let mut t_1012: Arc<str> = Arc::<str>::from("");
let mut t_1013: Arc<str> = Arc::<str>::from("");
let mut t_1014: Arc<str> = Arc::<str>::from("");
let mut t_1015: Arc<str> = Arc::<str>::from("");
let mut x_1016: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1017: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1018: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1019: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_1020: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_1021: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1022: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_1023: u64 = 0u64;
let mut t_1024: u64 = 0u64;
let mut t_1026: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_1027: Arc<str> = Arc::<str>::from("");
let mut t_1028: Arc<str> = Arc::<str>::from("");
let mut x_1029: Arc<str> = Arc::<str>::from("");
let mut t_1030: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1031: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_1032: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1033: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_1034: Arc<str> = Arc::<str>::from("");
let mut t_1035: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1036: Arc<str> = Arc::<str>::from("");
let mut t_1037: Arc<str> = Arc::<str>::from("");
let mut x_1038: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_1039: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_1040: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_1041: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1042: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_1043: Arc<Vec<Tstd_Tuple2_ee79482c>> = Arc::new(Vec::new());
let mut t_1044: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1045: Tstd_Tuple2_ee79482c = Tstd_Tuple2_ee79482c::__nm_zero();
let mut t_1046: u64 = 0u64;
let mut t_1047: u64 = 0u64;
let mut t_1049: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1050: Arc<str> = Arc::<str>::from("");
let mut t_1051: u8 = 0u8;
let mut t_1052: u8 = 0u8;
let mut t_1053: Arc<str> = Arc::<str>::from("");
let mut t_1054: Arc<str> = Arc::<str>::from("");
let mut t_1055: Arc<str> = Arc::<str>::from("");
let mut x_1056: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1057: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1058: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1059: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut v_1060: Arc<str> = Arc::<str>::from("");
let mut v_1061: Arc<str> = Arc::<str>::from("");
let mut v_1062: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1063: Arc<str> = Arc::<str>::from("");
let mut v_1064: Arc<str> = Arc::<str>::from("");
let mut v_1065: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1066: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1067: Arc<str> = Arc::<str>::from("");
let mut t_1068: Arc<str> = Arc::<str>::from("");
let mut t_1069: Arc<str> = Arc::<str>::from("");
let mut x_1070: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1071: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1072: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1073: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1074: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1075: Tstrata_types_ArgSource = Tstrata_types_ArgSource::__nm_zero();
let mut v_1076: Arc<str> = Arc::<str>::from("");
let mut v_1077: Arc<str> = Arc::<str>::from("");
let mut v_1078: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1079: Arc<str> = Arc::<str>::from("");
let mut v_1080: Arc<str> = Arc::<str>::from("");
let mut t_1081: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1082: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_1083: Tstd_Option_52fe7aae = Tstd_Option_52fe7aae::__nm_zero();
let mut t_1084: Arc<str> = Arc::<str>::from("");
let mut t_1085: Arc<str> = Arc::<str>::from("");
let mut x_1086: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_1087: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_1088: u8 = 0u8;
let mut t_1089: u8 = 0u8;
let mut t_1090: Arc<str> = Arc::<str>::from("");
let mut t_1091: Arc<str> = Arc::<str>::from("");
let mut t_1092: Arc<str> = Arc::<str>::from("");
let mut x_1093: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1102: Arc<dyn Fn(Tstrata_types_ArgSource) -> u8> = (Arc::new(|_p0: Tstrata_types_ArgSource| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>);
let mut t_1103: Tstd_Map_be31dcb4 = Tstd_Map_be31dcb4::__nm_zero();
let mut t_1104: Arc<Vec<Tstrata_types_ArgSource>> = Arc::new(Vec::new());
let mut t_1105: u8 = 0u8;
let mut t_1106: Arc<str> = Arc::<str>::from("");
let mut t_1107: Arc<str> = Arc::<str>::from("");
let mut t_1108: Arc<str> = Arc::<str>::from("");
let mut x_1109: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1110: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1111: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1112: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1113: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_1117: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_1118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1119: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1121: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1122: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut v_1123: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_1124: Arc<Vec<Tstd_Tuple2_5e3756a3>> = Arc::new(Vec::new());
let mut t_1125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1126: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut t_1127: u64 = 0u64;
let mut t_1128: u64 = 0u64;
let mut t_1130: Tstrata_types_RowMark = Tstrata_types_RowMark::__nm_zero();
let mut t_1131: Arc<str> = Arc::<str>::from("");
let mut t_1132: Arc<str> = Arc::<str>::from("");
let mut x_1133: Arc<str> = Arc::<str>::from("");
let mut t_1134: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1135: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_1136: Arc<str> = Arc::<str>::from("");
let mut t_1137: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_1138: Tstd_Tuple4_4e479f68 = Tstd_Tuple4_4e479f68::__nm_zero();
let mut x_1139: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1140: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1141: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1142: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1143: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1144: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1145: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut v_1146: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_1147: Arc<Vec<Tstd_Tuple2_00fe6f7c>> = Arc::new(Vec::new());
let mut t_1148: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1149: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut t_1150: u64 = 0u64;
let mut t_1151: u64 = 0u64;
let mut t_1153: Tstrata_types_RowJoin = Tstrata_types_RowJoin::__nm_zero();
let mut t_1154: Arc<str> = Arc::<str>::from("");
let mut t_1155: Arc<str> = Arc::<str>::from("");
let mut x_1156: Arc<str> = Arc::<str>::from("");
let mut t_1157: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_1158: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_1159: Arc<str> = Arc::<str>::from("");
let mut t_1160: Tstd_Option_4754939d = Tstd_Option_4754939d::__nm_zero();
let mut t_1161: Tstd_Tuple4_4e479f68 = Tstd_Tuple4_4e479f68::__nm_zero();
let mut x_1162: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1163: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1165: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1166: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1167: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1168: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1169: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1170: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_1171: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1172: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1173: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1174: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1175: u64 = 0u64;
let mut t_1176: u64 = 0u64;
let mut t_1178: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1179: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1180: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_1181: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1182: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_1183: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_1184: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut r_1185: u8 = 0u8;
let mut r_1186: u8 = 0u8;
let mut t_1187: u8 = 0u8;
let mut t_1188: Arc<str> = Arc::<str>::from("");
let mut t_1189: Arc<str> = Arc::<str>::from("");
let mut t_1190: Arc<str> = Arc::<str>::from("");
let mut t_1191: Arc<str> = Arc::<str>::from("");
let mut x_1192: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1193: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1194: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1195: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1196: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1197: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1198: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1199: u64 = 0u64;
let mut t_1200: u64 = 0u64;
let mut t_1202: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1203: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1204: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_1205: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1206: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_1207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1208: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_1209: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_1210: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_1211: u64 = 0u64;
let mut v_1212: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_1213: u8 = 0u8;
let mut r_1214: u8 = 0u8;
let mut t_1215: u8 = 0u8;
let mut t_1216: Arc<str> = Arc::<str>::from("");
let mut t_1217: Arc<str> = Arc::<str>::from("");
let mut t_1218: Arc<str> = Arc::<str>::from("");
let mut t_1219: Arc<str> = Arc::<str>::from("");
let mut x_1220: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1221: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1222: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1223: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1224: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1225: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_1226: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1227: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1228: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1229: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1230: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1231: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1232: Arc<str> = Arc::<str>::from("");
let mut t_1233: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_1234: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1235: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1236: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1237: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1238: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1239: u64 = 0u64;
let mut t_1240: u64 = 0u64;
let mut x_1242: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1243: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1244: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1245: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1246: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1247: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1248: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1249: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1250: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1251: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1252: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1253: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1254: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1255: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1256: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_1257: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_1 = a0.f_2.clone();
t_2 = k_std_map_keys_ba6a3fde(t_1);
x_3 = k_std_set_of_array_d69bd383_u(t_0, t_2);
t_4 = k_strata_kernel_limits_MAX_OBJECTS_47f36b38(0u8);
t_5 = a0.f_1.clone();
t_6 = k_std_map_size_009a48ad(t_5);
t_7 = __nm_blt(t_4, t_6);
if (t_7) != 0 {
t_8 = Arc::new(Vec::<Arc<str>>::new());
t_9 = a0.f_1.clone();
t_10 = k_std_map_size_009a48ad(t_9);
t_11 = __nm_bdec(t_10);
t_12 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" object types is more than the maximum of ")));
t_14 = k_strata_kernel_limits_MAX_OBJECTS_47f36b38(0u8);
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(&*(t_13), &*(t_15));
x_17 = { let mut __t = t_8; let __v = t_16; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_18 = x_17;
} else {
r_18 = Arc::new(Vec::<Arc<str>>::new());
}
x_19 = r_18;
t_20 = k_strata_kernel_limits_MAX_POLICIES_c54c2726(0u8);
t_21 = a0.f_6.clone();
t_22 = k_std_map_size_fe54ebdb(t_21);
t_23 = __nm_blt(t_20, t_22);
if (t_23) != 0 {
t_24 = a0.f_6.clone();
t_25 = k_std_map_size_fe54ebdb(t_24);
t_26 = __nm_bdec(t_25);
t_27 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(" policies is more than the maximum of ")));
t_29 = k_strata_kernel_limits_MAX_POLICIES_c54c2726(0u8);
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(&*(t_28), &*(t_30));
x_32 = { let mut __t = x_19; let __v = t_31; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_33 = x_32;
} else {
r_33 = x_19;
}
x_34 = r_33;
t_35 = k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(0u8);
t_36 = a0.f_8.clone();
t_37 = k_std_map_size_dbaeead2(t_36);
t_38 = __nm_blt(t_35, t_37);
if (t_38) != 0 {
t_39 = a0.f_8.clone();
t_40 = k_std_map_size_dbaeead2(t_39);
t_41 = __nm_bdec(t_40);
t_42 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_41));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from(" queries is more than the maximum of ")));
t_44 = k_strata_kernel_limits_MAX_QUERIES_7fcfd84e(0u8);
t_45 = __nm_bdec(t_44);
t_46 = __nm_cat(&*(t_43), &*(t_45));
x_47 = { let mut __t = x_34; let __v = t_46; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_48 = x_47;
} else {
r_48 = x_34;
}
x_49 = r_48;
t_50 = a0.f_8.clone();
t_51 = k_std_map_values_2725ca6a(t_50);
t_52 = x_49;
t_54 = 0u64;
t_55 = (t_51.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_51[__nm_ix(t_54)].clone();
t_57 = t_53.f_5.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_74 = t_52;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_58 = __f0.clone();
t_59 = (((v_58) == (0u32)) as u8);
t_60 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_61 = (((v_58) > (t_60)) as u8);
t_62 = ((t_59) | (t_61));
if (t_62) != 0 {
t_63 = t_53.f_0.clone();
t_64 = t_63.f_0.clone();
t_65 = __nm_cat(&*(Arc::<str>::from("limit: query ")), &*(t_64));
t_66 = __nm_cat(&*(t_65), &*(Arc::<str>::from(" declares a limit outside 1 to ")));
t_67 = k_strata_kernel_limits_MAX_PAGE_SIZE_76b179c8(0u8);
t_68 = __nm_bofu(((t_67) as u128));
t_69 = __nm_bdec(t_68);
t_70 = __nm_cat(&*(t_66), &*(t_69));
x_71 = { let mut __t = t_52; let __v = t_70; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_72 = x_71;
} else {
r_72 = t_52;
}
x_73 = r_72;
r_74 = x_73;
}
_ => {
__nm_trap();
}
}
}
x_75 = r_74;
t_76 = t_53.f_8.clone();
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_176 = x_75;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_77 = __f0.clone();
t_78 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_79 = a0.f_1.clone();
t_80 = t_53.f_1.clone();
t_81 = k_std_map_get_72d7be2b_u(t_78, t_79, t_80);
{ let __nm_s = t_81;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_102 = Tstd_Option_5cf8fb16 { v: Arc::new(__nm_Tstd_Option_5cf8fb16::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_82 = __f0.clone();
t_83 = v_77.f_0.clone();
t_84 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_83);
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_85 = __f0.clone();
t_86 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_87 = v_82.f_2.clone();
t_88 = k_std_map_get_57f6cd71_u(t_86, t_87, v_85);
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_99 = Tstd_Option_5cf8fb16 { v: Arc::new(__nm_Tstd_Option_5cf8fb16::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_89 = __f0.clone();
t_90 = v_89.f_2.clone();
t_91 = k_strata_kernel_types_FieldType_ref_target_01044950(t_90);
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_98 = Tstd_Option_5cf8fb16 { v: Arc::new(__nm_Tstd_Option_5cf8fb16::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_92 = __f0.clone();
t_93 = v_92.f_0.clone();
t_94 = t_53.f_1.clone();
t_95 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_93, t_94);
t_96 = v_92.f_2.clone();
t_97 = Tstd_Tuple2_63fbd647 { f_0: t_95, f_1: t_96 };
r_98 = Tstd_Option_5cf8fb16 { v: Arc::new(__nm_Tstd_Option_5cf8fb16::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_98;
}
_ => {
__nm_trap();
}
}
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_100 = __f0.clone();
r_101 = Tstd_Option_5cf8fb16 { v: Arc::new(__nm_Tstd_Option_5cf8fb16::C0) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
__nm_trap();
}
}
}
x_103 = r_102;
{ let __nm_s = x_103;
match &*__nm_s.v {
__nm_Tstd_Option_5cf8fb16::C0 => {
r_108 = 0u8;
}
__nm_Tstd_Option_5cf8fb16::C1(__f0) => {
v_104 = __f0.clone();
t_105 = v_104.f_0.clone();
t_106 = v_104.f_1.clone();
t_107 = ((t_106) ^ (1u8));
r_108 = ((t_105) & (t_107));
}
_ => {
__nm_trap();
}
}
}
t_109 = ((r_108) ^ (1u8));
if (t_109) != 0 {
t_110 = t_53.f_0.clone();
t_111 = t_110.f_0.clone();
t_112 = __nm_cat(&*(Arc::<str>::from("tree: query ")), &*(t_111));
t_113 = __nm_cat(&*(t_112), &*(Arc::<str>::from(" names ")));
t_114 = v_77.f_0.clone();
t_115 = __nm_cat(&*(t_113), &*(t_114));
t_116 = __nm_cat(&*(t_115), &*(Arc::<str>::from(" as its parent field, which is not a single reference to ")));
t_117 = t_53.f_1.clone();
t_118 = t_117.f_0.clone();
t_119 = __nm_cat(&*(t_116), &*(t_118));
x_120 = { let mut __t = x_75; let __v = t_119; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_121 = x_120;
} else {
r_121 = x_75;
}
x_122 = r_121;
t_123 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_124 = t_53.f_3.clone();
t_125 = v_77.f_1.clone();
t_126 = k_std_set_has_d3ea80de_u(t_123, t_124, t_125);
t_127 = ((t_126) ^ (1u8));
if (t_127) != 0 {
t_128 = t_53.f_0.clone();
t_129 = t_128.f_0.clone();
t_130 = __nm_cat(&*(Arc::<str>::from("tree: query ")), &*(t_129));
t_131 = __nm_cat(&*(t_130), &*(Arc::<str>::from(" names ")));
t_132 = v_77.f_1.clone();
t_133 = __nm_cat(&*(t_131), &*(t_132));
t_134 = __nm_cat(&*(t_133), &*(Arc::<str>::from(" as its root, which it does not declare as a parameter")));
x_135 = { let mut __t = x_122; let __v = t_134; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_136 = x_135;
} else {
r_136 = x_122;
}
x_137 = r_136;
t_138 = v_77.f_2.clone();
t_139 = (((t_138) == (0u32)) as u8);
t_140 = v_77.f_2.clone();
t_141 = k_strata_kernel_limits_MAX_TREE_DEPTH_dd22196b(0u8);
t_142 = (((t_140) > (t_141)) as u8);
t_143 = ((t_139) | (t_142));
if (t_143) != 0 {
t_144 = t_53.f_0.clone();
t_145 = t_144.f_0.clone();
t_146 = __nm_cat(&*(Arc::<str>::from("tree: query ")), &*(t_145));
t_147 = __nm_cat(&*(t_146), &*(Arc::<str>::from(" declares a depth outside 1 to ")));
t_148 = k_strata_kernel_limits_MAX_TREE_DEPTH_dd22196b(0u8);
t_149 = __nm_bofu(((t_148) as u128));
t_150 = __nm_bdec(t_149);
t_151 = __nm_cat(&*(t_147), &*(t_150));
x_152 = { let mut __t = x_137; let __v = t_151; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_153 = x_152;
} else {
r_153 = x_137;
}
x_154 = r_153;
t_155 = t_53.f_4.clone();
t_156 = __nm_bofu((((t_155.len() as u64)) as u128));
t_157 = Big::S(0i64);
t_158 = __nm_beq(t_156, t_157);
t_159 = ((t_158) ^ (1u8));
t_160 = t_53.f_5.clone();
{ let __nm_s = t_160;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_162 = 0u8;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_161 = __f0.clone();
r_162 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_163 = ((t_159) | (r_162));
t_164 = t_53.f_6.clone();
{ let __nm_s = t_164;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_166 = 0u8;
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_165 = __f0.clone();
r_166 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_167 = ((t_163) | (r_166));
if (t_167) != 0 {
t_168 = t_53.f_0.clone();
t_169 = t_168.f_0.clone();
t_170 = __nm_cat(&*(Arc::<str>::from("tree: query ")), &*(t_169));
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" orders, limits or aggregates a descendants read, which has its own order and no aggregates")));
x_172 = { let mut __t = x_154; let __v = t_171; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_173 = x_172;
} else {
r_173 = x_154;
}
x_174 = r_173;
x_175 = x_174;
r_176 = x_175;
}
_ => {
__nm_trap();
}
}
}
x_177 = r_176;
x_178 = x_177;
t_52 = x_178;
t_54 = (t_54).wrapping_add(1u64);
}
x_179 = t_52;
t_180 = a0.f_1.clone();
t_181 = k_std_map_values_0e7cc881(t_180);
t_182 = x_179;
t_184 = 0u64;
t_185 = (t_181.len() as u64);
'l_L_186: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_184) >= (t_185)) as u8)) != 0 {
break 'l_L_186;
} else {
}
t_183 = t_181[__nm_ix(t_184)].clone();
t_187 = k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(0u8);
t_188 = t_183.f_2.clone();
t_189 = k_std_map_size_d50f4068(t_188);
t_190 = __nm_blt(t_187, t_189);
if (t_190) != 0 {
t_191 = t_183.f_0.clone();
t_192 = t_191.f_0.clone();
t_193 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_192));
t_194 = __nm_cat(&*(t_193), &*(Arc::<str>::from(" has ")));
t_195 = t_183.f_2.clone();
t_196 = k_std_map_size_d50f4068(t_195);
t_197 = __nm_bdec(t_196);
t_198 = __nm_cat(&*(t_194), &*(t_197));
t_199 = __nm_cat(&*(t_198), &*(Arc::<str>::from(" fields, more than the maximum of ")));
t_200 = k_strata_kernel_limits_MAX_FIELDS_PER_OBJE_ff14ced2(0u8);
t_201 = __nm_bdec(t_200);
t_202 = __nm_cat(&*(t_199), &*(t_201));
x_203 = { let mut __t = t_182; let __v = t_202; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_204 = x_203;
} else {
r_204 = t_182;
}
x_205 = r_204;
t_206 = t_183.f_2.clone();
t_207 = k_std_set_empty_f00da84b();
t_208 = a0.f_1.clone();
x_209 = Tstrata_kernel_expr_TypeEnv { f_0: t_206, f_1: t_207, f_2: x_3.clone(), f_3: t_208 };
t_210 = t_183.f_2.clone();
t_211 = k_std_map_values_e3472a93(t_210);
t_212 = x_205;
t_214 = 0u64;
t_215 = (t_211.len() as u64);
'l_L_216: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_214) >= (t_215)) as u8)) != 0 {
break 'l_L_216;
} else {
}
t_213 = t_211[__nm_ix(t_214)].clone();
t_217 = t_183.f_0.clone();
t_218 = t_217.f_0.clone();
t_219 = __nm_cat(&*(t_218), &*(Arc::<str>::from(".")));
t_220 = t_213.f_0.clone();
t_221 = t_220.f_0.clone();
x_222 = __nm_cat(&*(t_219), &*(t_221));
t_223 = t_213.f_2.clone();
t_224 = k_strata_kernel_types_FieldType_ref_target_01044950(t_223);
{ let __nm_s = t_224;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_239 = t_212;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_225 = __f0.clone();
t_226 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_227 = a0.f_1.clone();
t_228 = v_225.f_0.clone();
t_229 = k_std_map_has_603daa88_u(t_226, t_227, t_228);
t_230 = ((t_229) ^ (1u8));
if (t_230) != 0 {
t_231 = __nm_cat(&*(x_222.clone()), &*(Arc::<str>::from(": refers to unknown object type ")));
t_232 = v_225.f_0.clone();
t_233 = t_232.f_0.clone();
t_234 = __nm_cat(&*(t_231), &*(t_233));
x_235 = { let mut __t = t_212; let __v = t_234; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_236 = x_235;
} else {
r_236 = t_212;
}
x_237 = r_236;
x_238 = x_237;
r_239 = x_238;
}
_ => {
__nm_trap();
}
}
}
x_240 = r_239;
t_241 = t_213.f_2.clone();
{ let __nm_s = t_241;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_264 = x_240;
}
__nm_Tstrata_types_FieldType::C1 => {
r_264 = x_240;
}
__nm_Tstrata_types_FieldType::C2 => {
r_264 = x_240;
}
__nm_Tstrata_types_FieldType::C3 => {
r_264 = x_240;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_242 = __f0.clone();
v_243 = __f1.clone();
r_264 = x_240;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_244 = __f0.clone();
{ let __nm_s = v_244;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_251 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_251 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_251 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_251 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_245 = __f0.clone();
v_246 = __f1.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_247 = __f0.clone();
r_251 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_248 = __f0.clone();
v_249 = __f1.clone();
v_250 = __f2.clone();
r_251 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_251 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_251) != 0 {
t_252 = __nm_cat(&*(x_222.clone()), &*(Arc::<str>::from(": nested lists are not supported")));
x_253 = { let mut __t = x_240; let __v = t_252; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_254 = x_253;
} else {
r_254 = x_240;
}
x_255 = r_254;
t_256 = t_213.f_4.clone();
if (t_256) != 0 {
t_257 = __nm_cat(&*(x_222.clone()), &*(Arc::<str>::from(": a list field cannot be unique")));
x_258 = { let mut __t = x_255; let __v = t_257; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_259 = x_258;
} else {
r_259 = x_255;
}
x_260 = r_259;
r_264 = x_260;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_261 = __f0.clone();
v_262 = __f1.clone();
v_263 = __f2.clone();
r_264 = x_240;
}
__nm_Tstrata_types_FieldType::C7 => {
r_264 = x_240;
}
_ => {
__nm_trap();
}
}
}
x_265 = r_264;
t_266 = t_213.f_5.clone();
{ let __nm_s = t_266;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_281 = x_265;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_267 = __f0.clone();
t_268 = k_std_map_empty_709d5aea();
t_269 = k_std_set_empty_f00da84b();
t_270 = a0.f_1.clone();
x_271 = Tstrata_kernel_expr_TypeEnv { f_0: t_268, f_1: t_269, f_2: x_3.clone(), f_3: t_270 };
t_272 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_271);
t_273 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_267, t_272);
{ let __nm_s = t_273;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_274 = __f0.clone();
r_279 = x_265;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_275 = __f0.clone();
t_276 = __nm_cat(&*(x_222.clone()), &*(Arc::<str>::from(": default: ")));
t_277 = __nm_cat(&*(t_276), &*(v_275));
x_278 = { let mut __t = x_265; let __v = t_277; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_279 = x_278;
}
_ => {
__nm_trap();
}
}
}
x_280 = r_279;
r_281 = x_280;
}
_ => {
__nm_trap();
}
}
}
x_282 = r_281;
t_283 = t_213.f_6.clone();
{ let __nm_s = t_283;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_302 = x_282;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_284 = __f0.clone();
t_285 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_209.clone());
t_286 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_284, t_285);
{ let __nm_s = t_286;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_287 = __f0.clone();
{ let __nm_s = v_287.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_288 = 1u8;
}
__nm_Tstrata_types_Shape::C1 => {
r_288 = 0u8;
}
__nm_Tstrata_types_Shape::C2 => {
r_288 = 0u8;
}
__nm_Tstrata_types_Shape::C3 => {
r_288 = 0u8;
}
__nm_Tstrata_types_Shape::C4 => {
r_288 = 0u8;
}
__nm_Tstrata_types_Shape::C5 => {
r_288 = 0u8;
}
__nm_Tstrata_types_Shape::C6 => {
r_288 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_288) != 0 {
r_294 = x_282;
} else {
t_289 = __nm_cat(&*(x_222), &*(Arc::<str>::from(": read is ")));
t_290 = k_strata_kernel_debug_types_Shape_d236c0b5(v_287);
t_291 = __nm_cat(&*(t_289), &*(t_290));
t_292 = __nm_cat(&*(t_291), &*(Arc::<str>::from(", not a truth value")));
x_293 = { let mut __t = x_282; let __v = t_292; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_294 = x_293;
}
x_295 = r_294;
r_300 = x_295;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_296 = __f0.clone();
t_297 = __nm_cat(&*(x_222), &*(Arc::<str>::from(": read: ")));
t_298 = __nm_cat(&*(t_297), &*(v_296));
x_299 = { let mut __t = x_282; let __v = t_298; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_300 = x_299;
}
_ => {
__nm_trap();
}
}
}
x_301 = r_300;
r_302 = x_301;
}
_ => {
__nm_trap();
}
}
}
x_303 = r_302;
x_304 = x_303;
t_212 = x_304;
t_214 = (t_214).wrapping_add(1u64);
}
x_305 = t_212;
x_306 = k_strata_kernel_computed_problems_7588fade_u(a0.clone(), t_183.clone(), x_3.clone(), x_305);
t_307 = t_183.f_3.clone();
t_308 = k_std_map_values_8ee93d36(t_307);
t_309 = x_306;
t_311 = 0u64;
t_312 = (t_308.len() as u64);
'l_L_313: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_311) >= (t_312)) as u8)) != 0 {
break 'l_L_313;
} else {
}
t_310 = t_308[__nm_ix(t_311)].clone();
t_314 = t_310.f_1.clone();
t_315 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_209.clone());
t_316 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_314, t_315);
{ let __nm_s = t_316;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_317 = __f0.clone();
{ let __nm_s = v_317.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_318 = 1u8;
}
__nm_Tstrata_types_Shape::C1 => {
r_318 = 0u8;
}
__nm_Tstrata_types_Shape::C2 => {
r_318 = 0u8;
}
__nm_Tstrata_types_Shape::C3 => {
r_318 = 0u8;
}
__nm_Tstrata_types_Shape::C4 => {
r_318 = 0u8;
}
__nm_Tstrata_types_Shape::C5 => {
r_318 = 0u8;
}
__nm_Tstrata_types_Shape::C6 => {
r_318 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_318) != 0 {
r_330 = t_309;
} else {
t_319 = t_183.f_0.clone();
t_320 = t_319.f_0.clone();
t_321 = __nm_cat(&*(t_320), &*(Arc::<str>::from(".")));
t_322 = t_310.f_0.clone();
t_323 = t_322.f_0.clone();
t_324 = __nm_cat(&*(t_321), &*(t_323));
t_325 = __nm_cat(&*(t_324), &*(Arc::<str>::from(": constraint is ")));
t_326 = k_strata_kernel_debug_types_Shape_d236c0b5(v_317);
t_327 = __nm_cat(&*(t_325), &*(t_326));
t_328 = __nm_cat(&*(t_327), &*(Arc::<str>::from(", not a truth value")));
x_329 = { let mut __t = t_309; let __v = t_328; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_330 = x_329;
}
x_331 = r_330;
r_342 = x_331;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_332 = __f0.clone();
t_333 = t_183.f_0.clone();
t_334 = t_333.f_0.clone();
t_335 = __nm_cat(&*(t_334), &*(Arc::<str>::from(".")));
t_336 = t_310.f_0.clone();
t_337 = t_336.f_0.clone();
t_338 = __nm_cat(&*(t_335), &*(t_337));
t_339 = __nm_cat(&*(t_338), &*(Arc::<str>::from(": ")));
t_340 = __nm_cat(&*(t_339), &*(v_332));
x_341 = { let mut __t = t_309; let __v = t_340; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_342 = x_341;
}
_ => {
__nm_trap();
}
}
}
x_343 = r_342;
x_344 = x_343;
t_309 = x_344;
t_311 = (t_311).wrapping_add(1u64);
}
x_345 = t_309;
t_346 = t_183.f_4.clone();
{ let __nm_s = t_346;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_348 = 1u8;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_347 = __f0.clone();
r_348 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_353 = { (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_349(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_354 = t_183.f_2.clone();
t_355 = k_std_map_values_e3472a93(t_354);
t_356 = k_std_array_any_8517e7e8_u(t_353, t_355);
t_357 = ((r_348) & (t_356));
if (t_357) != 0 {
t_358 = t_183.f_0.clone();
t_359 = t_358.f_0.clone();
t_360 = __nm_cat(&*(t_359), &*(Arc::<str>::from(": a type with a personal field must declare retention (D-6584)")));
x_361 = { let mut __t = x_345; let __v = t_360; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_362 = x_361;
} else {
r_362 = x_345;
}
x_363 = r_362;
x_364 = x_363;
t_182 = x_364;
t_184 = (t_184).wrapping_add(1u64);
}
x_365 = t_182;
t_366 = a0.f_3.clone();
{ let __nm_s = t_366;
match &*__nm_s.v {
__nm_Tstd_Option_d6ed177d::C0 => {
r_442 = x_365;
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_367 = __f0.clone();
t_368 = k_std_map_entries_36f3a1b3(v_367);
t_369 = x_365;
t_371 = 0u64;
t_372 = (t_368.len() as u64);
'l_L_373: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_371) >= (t_372)) as u8)) != 0 {
break 'l_L_373;
} else {
}
t_370 = t_368[__nm_ix(t_371)].clone();
t_374 = t_370.f_0.clone();
t_375 = t_374.f_0.clone();
x_376 = __nm_cat(&*(Arc::<str>::from("role ")), &*(t_375));
t_377 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_378 = t_370.f_0.clone();
t_379 = k_std_set_has_4580e789_u(t_377, x_3.clone(), t_378);
t_380 = ((t_379) ^ (1u8));
if (t_380) != 0 {
t_381 = __nm_cat(&*(x_376.clone()), &*(Arc::<str>::from(": permissions of an unknown role")));
x_382 = { let mut __t = t_369; let __v = t_381; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_383 = x_382;
} else {
r_383 = t_369;
}
x_384 = r_383;
t_385 = t_370.f_0.clone();
t_386 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_387 = k_strata_types_RoleId_eq_72a603d0_u(t_385, t_386);
if (t_387) != 0 {
t_388 = __nm_cat(&*(x_376.clone()), &*(Arc::<str>::from(": the owner role holds every permission")));
x_389 = { let mut __t = x_384; let __v = t_388; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_390 = x_389;
} else {
r_390 = x_384;
}
x_391 = r_390;
t_392 = t_370.f_1.clone();
t_393 = x_391;
t_395 = 0u64;
t_396 = (t_392.len() as u64);
'l_L_397: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_395) >= (t_396)) as u8)) != 0 {
break 'l_L_397;
} else {
}
t_394 = t_392[__nm_ix(t_395)].clone();
{ let __nm_s = t_394;
match &*__nm_s.v {
__nm_Tstrata_types_Permission::C0(__f0) => {
v_398 = __f0.clone();
t_399 = k_std_str_trim_f3b21b62(v_398.clone());
t_400 = __nm_bofu(((__nm_slen(&*(t_399))) as u128));
t_401 = Big::S(0i64);
t_402 = __nm_beq(t_400, t_401);
if (t_402) != 0 {
t_403 = __nm_cat(&*(x_376.clone()), &*(Arc::<str>::from(": a capability needs a name")));
x_404 = { let mut __t = t_393; let __v = t_403; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_413 = x_404;
} else {
t_405 = t_370.f_0.clone();
t_406 = k_strata_kernel_capabilities_grant_problem_33cb81c1_u(a0.clone(), t_405, v_398);
{ let __nm_s = t_406;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_411 = t_393;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_407 = __f0.clone();
t_408 = __nm_cat(&*(x_376.clone()), &*(Arc::<str>::from(": ")));
t_409 = __nm_cat(&*(t_408), &*(v_407));
x_410 = { let mut __t = t_393; let __v = t_409; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_411 = x_410;
}
_ => {
__nm_trap();
}
}
}
x_412 = r_411;
r_413 = x_412;
}
x_414 = r_413;
r_437 = x_414;
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
v_415 = __f0.clone();
v_416 = __f1.clone();
t_417 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_418 = a0.f_1.clone();
t_419 = k_std_map_has_603daa88_u(t_417, t_418, v_415.clone());
t_420 = ((t_419) ^ (1u8));
if (t_420) != 0 {
t_421 = __nm_cat(&*(x_376.clone()), &*(Arc::<str>::from(": permission on unknown object type ")));
t_422 = v_415.f_0.clone();
t_423 = __nm_cat(&*(t_421), &*(t_422));
x_424 = { let mut __t = t_393; let __v = t_423; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_425 = x_424;
} else {
r_425 = t_393;
}
x_426 = r_425;
t_427 = k_std_set_size_29fe46a7(v_416);
t_428 = Big::S(0i64);
t_429 = __nm_beq(t_427, t_428);
if (t_429) != 0 {
t_430 = __nm_cat(&*(x_376.clone()), &*(Arc::<str>::from(": permission on ")));
t_431 = v_415.f_0.clone();
t_432 = __nm_cat(&*(t_430), &*(t_431));
t_433 = __nm_cat(&*(t_432), &*(Arc::<str>::from(" names no action")));
x_434 = { let mut __t = x_426; let __v = t_433; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_435 = x_434;
} else {
r_435 = x_426;
}
x_436 = r_435;
r_437 = x_436;
}
_ => {
__nm_trap();
}
}
}
x_438 = r_437;
t_393 = x_438;
t_395 = (t_395).wrapping_add(1u64);
}
x_439 = t_393;
x_440 = x_439;
t_369 = x_440;
t_371 = (t_371).wrapping_add(1u64);
}
x_441 = t_369;
r_442 = x_441;
}
_ => {
__nm_trap();
}
}
}
x_443 = r_442;
t_444 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a0.clone());
t_445 = x_443;
t_447 = 0u64;
t_448 = (t_444.len() as u64);
'l_L_449: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_447) >= (t_448)) as u8)) != 0 {
break 'l_L_449;
} else {
}
t_446 = t_444[__nm_ix(t_447)].clone();
t_450 = t_446.f_0.clone();
t_451 = t_450.f_0.clone();
x_452 = __nm_cat(&*(Arc::<str>::from("team ")), &*(t_451));
t_453 = t_446.f_3.clone();
t_454 = k_std_set_elements_7ed4fff1(t_453);
t_455 = t_445;
t_457 = 0u64;
t_458 = (t_454.len() as u64);
'l_L_459: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_457) >= (t_458)) as u8)) != 0 {
break 'l_L_459;
} else {
}
t_456 = t_454[__nm_ix(t_457)].clone();
t_460 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_461 = k_std_set_has_4580e789_u(t_460, x_3.clone(), t_456.clone());
t_462 = ((t_461) ^ (1u8));
if (t_462) != 0 {
t_463 = __nm_cat(&*(x_452.clone()), &*(Arc::<str>::from(": unknown role ")));
t_464 = t_456.f_0.clone();
t_465 = __nm_cat(&*(t_463), &*(t_464));
x_466 = { let mut __t = t_455; let __v = t_465; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_467 = x_466;
} else {
r_467 = t_455;
}
x_468 = r_467;
t_469 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_470 = k_strata_types_RoleId_eq_72a603d0_u(t_456, t_469);
if (t_470) != 0 {
t_471 = __nm_cat(&*(x_452.clone()), &*(Arc::<str>::from(": everyone already holds public")));
x_472 = { let mut __t = x_468; let __v = t_471; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_473 = x_472;
} else {
r_473 = x_468;
}
x_474 = r_473;
t_455 = x_474;
t_457 = (t_457).wrapping_add(1u64);
}
x_475 = t_455;
x_476 = x_475;
t_445 = x_476;
t_447 = (t_447).wrapping_add(1u64);
}
x_477 = t_445;
t_478 = k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1(a0.clone());
t_479 = x_477;
t_481 = 0u64;
t_482 = (t_478.len() as u64);
'l_L_483: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_481) >= (t_482)) as u8)) != 0 {
break 'l_L_483;
} else {
}
t_480 = t_478[__nm_ix(t_481)].clone();
t_484 = t_480.f_0.clone();
t_485 = t_484.f_0.clone();
x_486 = __nm_cat(&*(Arc::<str>::from("invitation ")), &*(t_485));
t_487 = t_480.f_1.clone();
t_488 = __nm_bofu(((__nm_slen(&*(t_487))) as u128));
t_489 = Big::S(0i64);
t_490 = __nm_beq(t_488, t_489);
if (t_490) != 0 {
t_491 = __nm_cat(&*(x_486.clone()), &*(Arc::<str>::from(": names no address")));
x_492 = { let mut __t = t_479; let __v = t_491; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_493 = x_492;
} else {
r_493 = t_479;
}
x_494 = r_493;
t_495 = t_480.f_2.clone();
t_496 = k_std_set_elements_7ed4fff1(t_495);
t_497 = x_494;
t_499 = 0u64;
t_500 = (t_496.len() as u64);
'l_L_501: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_499) >= (t_500)) as u8)) != 0 {
break 'l_L_501;
} else {
}
t_498 = t_496[__nm_ix(t_499)].clone();
t_502 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_503 = k_std_set_has_4580e789_u(t_502, x_3.clone(), t_498.clone());
t_504 = ((t_503) ^ (1u8));
if (t_504) != 0 {
t_505 = __nm_cat(&*(x_486.clone()), &*(Arc::<str>::from(": unknown role ")));
t_506 = t_498.f_0.clone();
t_507 = __nm_cat(&*(t_505), &*(t_506));
x_508 = { let mut __t = t_497; let __v = t_507; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_509 = x_508;
} else {
r_509 = t_497;
}
x_510 = r_509;
t_497 = x_510;
t_499 = (t_499).wrapping_add(1u64);
}
x_511 = t_497;
x_512 = x_511;
t_479 = x_512;
t_481 = (t_481).wrapping_add(1u64);
}
x_513 = t_479;
x_514 = k_strata_kernel_scoped_problems_a1b41f88_u(a0.clone(), x_513);
t_515 = a0.f_6.clone();
t_516 = k_std_map_values_8f64977d(t_515);
t_517 = x_514;
t_519 = 0u64;
t_520 = (t_516.len() as u64);
'l_L_521: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_519) >= (t_520)) as u8)) != 0 {
break 'l_L_521;
} else {
}
t_518 = t_516[__nm_ix(t_519)].clone();
t_522 = t_518.f_0.clone();
t_523 = t_522.f_0.clone();
x_524 = __nm_cat(&*(Arc::<str>::from("policy ")), &*(t_523));
t_525 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_526 = t_518.f_1.clone();
t_527 = k_std_set_has_4580e789_u(t_525, x_3.clone(), t_526);
t_528 = ((t_527) ^ (1u8));
if (t_528) != 0 {
t_529 = __nm_cat(&*(x_524.clone()), &*(Arc::<str>::from(": unknown role ")));
t_530 = t_518.f_1.clone();
t_531 = t_530.f_0.clone();
t_532 = __nm_cat(&*(t_529), &*(t_531));
x_533 = { let mut __t = t_517; let __v = t_532; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_534 = x_533;
} else {
r_534 = t_517;
}
x_535 = r_534;
t_536 = t_518.f_1.clone();
t_537 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_538 = k_strata_types_RoleId_eq_72a603d0_u(t_536, t_537);
if (t_538) != 0 {
t_539 = __nm_cat(&*(x_524.clone()), &*(Arc::<str>::from(": the owner role needs no policy")));
x_540 = { let mut __t = x_535; let __v = t_539; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_541 = x_540;
} else {
r_541 = x_535;
}
x_542 = r_541;
t_543 = t_518.f_2.clone();
{ let __nm_s = t_543;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_544 = __f0.clone();
t_545 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_546 = a0.f_1.clone();
t_547 = k_std_map_get_72d7be2b_u(t_545, t_546, v_544);
{ let __nm_s = t_547;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_550 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_548 = __f0.clone();
t_549 = v_548.f_2.clone();
r_550 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C1(t_549)) };
}
_ => {
__nm_trap();
}
}
}
r_553 = r_550;
}
__nm_Tstrata_types_Resource::C1 => {
r_553 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C0) };
}
__nm_Tstrata_types_Resource::C2 => {
r_553 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C0) };
}
__nm_Tstrata_types_Resource::C3 => {
r_553 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C0) };
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_551 = __f0.clone();
t_552 = k_strata_kernel_ledger_policy_fields_b1f74f63(0u8);
r_553 = Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C1(t_552)) };
}
_ => {
__nm_trap();
}
}
}
x_554 = r_553;
t_555 = t_518.f_2.clone();
{ let __nm_s = t_555;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_556 = __f0.clone();
t_557 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_558 = a0.f_1.clone();
t_559 = k_std_map_get_72d7be2b_u(t_557, t_558, v_556.clone());
{ let __nm_s = t_559;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_561 = 1u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_560 = __f0.clone();
r_561 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_561) != 0 {
t_562 = __nm_cat(&*(x_524.clone()), &*(Arc::<str>::from(": unknown object type ")));
t_563 = v_556.f_0.clone();
t_564 = __nm_cat(&*(t_562), &*(t_563));
x_565 = { let mut __t = x_542; let __v = t_564; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_566 = x_565;
} else {
r_566 = x_542;
}
x_567 = r_566;
r_569 = x_567;
}
__nm_Tstrata_types_Resource::C1 => {
r_569 = x_542;
}
__nm_Tstrata_types_Resource::C2 => {
r_569 = x_542;
}
__nm_Tstrata_types_Resource::C3 => {
r_569 = x_542;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_568 = __f0.clone();
r_569 = x_542;
}
_ => {
__nm_trap();
}
}
}
x_570 = r_569;
x_571 = k_strata_kernel_ledger_policy_policy_probl_e569ea4e_u(a0.clone(), t_518.clone(), x_524.clone(), x_570);
t_572 = t_518.f_2.clone();
{ let __nm_s = t_572;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_573 = __f0.clone();
r_575 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_575 = 0u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_575 = 1u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_575 = 1u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_574 = __f0.clone();
r_575 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_576 = r_575;
t_577 = t_518.f_3.clone();
t_578 = k_std_set_elements_39aac489(t_577);
t_579 = x_571;
t_581 = 0u64;
t_582 = (t_578.len() as u64);
'l_L_583: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_581) >= (t_582)) as u8)) != 0 {
break 'l_L_583;
} else {
}
t_580 = t_578[__nm_ix(t_581)].clone();
{ let __nm_s = t_580.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
r_584 = 0u8;
}
__nm_Tstrata_types_Action::C1 => {
r_584 = 0u8;
}
__nm_Tstrata_types_Action::C2 => {
r_584 = 0u8;
}
__nm_Tstrata_types_Action::C3 => {
r_584 = 0u8;
}
__nm_Tstrata_types_Action::C4 => {
r_584 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_585 = (((x_576) == (r_584)) as u8);
t_586 = ((t_585) ^ (1u8));
if (t_586) != 0 {
t_587 = __nm_cat(&*(x_524.clone()), &*(Arc::<str>::from(": action ")));
t_588 = k_strata_kernel_debug_types_Action_c1269c7d(t_580);
t_589 = __nm_cat(&*(t_587), &*(t_588));
t_590 = __nm_cat(&*(t_589), &*(Arc::<str>::from(" does not fit the resource")));
x_591 = { let mut __t = t_579; let __v = t_590; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_592 = x_591;
} else {
r_592 = t_579;
}
x_593 = r_592;
t_579 = x_593;
t_581 = (t_581).wrapping_add(1u64);
}
x_594 = t_579;
t_595 = t_518.f_4.clone();
{ let __nm_s = t_595;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_621 = x_594;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_596 = __f0.clone();
{ let __nm_s = x_554;
match &*__nm_s.v {
__nm_Tstd_Option_2433a560::C0 => {
r_598 = k_std_map_empty_709d5aea();
}
__nm_Tstd_Option_2433a560::C1(__f0) => {
v_597 = __f0.clone();
r_598 = v_597;
}
_ => {
__nm_trap();
}
}
}
t_599 = k_std_set_empty_f00da84b();
t_600 = a0.f_1.clone();
x_601 = Tstrata_kernel_expr_TypeEnv { f_0: r_598, f_1: t_599, f_2: x_3.clone(), f_3: t_600 };
t_602 = t_518.f_2.clone();
{ let __nm_s = t_602;
match &*__nm_s.v {
__nm_Tstrata_types_Resource::C0(__f0) => {
v_603 = __f0.clone();
r_605 = 0u8;
}
__nm_Tstrata_types_Resource::C1 => {
r_605 = 1u8;
}
__nm_Tstrata_types_Resource::C2 => {
r_605 = 0u8;
}
__nm_Tstrata_types_Resource::C3 => {
r_605 = 0u8;
}
__nm_Tstrata_types_Resource::C4(__f0) => {
v_604 = __f0.clone();
r_605 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_606 = k_strata_kernel_schema_mentions_field_f70e150d(v_596.clone());
t_607 = ((r_605) & (t_606));
if (t_607) != 0 {
t_608 = __nm_cat(&*(x_524), &*(Arc::<str>::from(": a policy on every object cannot read fields")));
x_609 = { let mut __t = x_594; let __v = t_608; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_619 = x_609;
} else {
t_610 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_601);
t_611 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_596, t_610);
{ let __nm_s = t_611;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_612 = __f0.clone();
r_617 = x_594;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_613 = __f0.clone();
t_614 = __nm_cat(&*(x_524), &*(Arc::<str>::from(": ")));
t_615 = __nm_cat(&*(t_614), &*(v_613));
x_616 = { let mut __t = x_594; let __v = t_615; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_617 = x_616;
}
_ => {
__nm_trap();
}
}
}
x_618 = r_617;
r_619 = x_618;
}
x_620 = r_619;
r_621 = x_620;
}
_ => {
__nm_trap();
}
}
}
x_622 = r_621;
x_623 = x_622;
t_517 = x_623;
t_519 = (t_519).wrapping_add(1u64);
}
x_624 = t_517;
t_625 = a0.f_7.clone();
t_626 = k_std_map_values_c92b1204(t_625);
t_627 = x_624;
t_629 = 0u64;
t_630 = (t_626.len() as u64);
'l_L_631: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_629) >= (t_630)) as u8)) != 0 {
break 'l_L_631;
} else {
}
t_628 = t_626[__nm_ix(t_629)].clone();
t_632 = t_628.f_0.clone();
t_633 = t_632.f_0.clone();
x_634 = __nm_cat(&*(Arc::<str>::from("workflow ")), &*(t_633));
t_635 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_636 = a0.f_1.clone();
t_637 = t_628.f_1.clone();
t_638 = k_std_map_get_72d7be2b_u(t_635, t_636, t_637);
{ let __nm_s = t_638;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_639 = __nm_cat(&*(x_634), &*(Arc::<str>::from(": unknown object type ")));
t_640 = t_628.f_1.clone();
t_641 = t_640.f_0.clone();
t_642 = __nm_cat(&*(t_639), &*(t_641));
x_643 = { let mut __t = t_627; let __v = t_642; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_924 = x_643;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_644 = __f0.clone();
x_645 = v_644.f_2.clone();
t_646 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_647 = t_628.f_2.clone();
t_648 = k_std_map_get_57f6cd71_u(t_646, x_645.clone(), t_647);
{ let __nm_s = t_648;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_649 = __nm_cat(&*(x_634.clone()), &*(Arc::<str>::from(": unknown field ")));
t_650 = t_628.f_2.clone();
t_651 = t_650.f_0.clone();
t_652 = __nm_cat(&*(t_649), &*(t_651));
x_653 = { let mut __t = t_627; let __v = t_652; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_672 = x_653;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_654 = __f0.clone();
t_655 = v_654.f_2.clone();
{ let __nm_s = t_655;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_662 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_662 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_662 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_662 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_656 = __f0.clone();
v_657 = __f1.clone();
r_662 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_658 = __f0.clone();
r_662 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_659 = __f0.clone();
v_660 = __f1.clone();
v_661 = __f2.clone();
r_662 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_662 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_662) != 0 {
r_669 = t_627;
} else {
t_663 = __nm_cat(&*(x_634.clone()), &*(Arc::<str>::from(": field ")));
t_664 = t_628.f_2.clone();
t_665 = t_664.f_0.clone();
t_666 = __nm_cat(&*(t_663), &*(t_665));
t_667 = __nm_cat(&*(t_666), &*(Arc::<str>::from(" is not a string")));
x_668 = { let mut __t = t_627; let __v = t_667; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_669 = x_668;
}
x_670 = r_669;
x_671 = x_670;
r_672 = x_671;
}
_ => {
__nm_trap();
}
}
}
x_673 = r_672;
t_674 = t_628.f_3.clone();
t_675 = k_std_set_size_09cafd70(t_674);
t_676 = Big::S(0i64);
t_677 = __nm_beq(t_675, t_676);
if (t_677) != 0 {
t_678 = __nm_cat(&*(x_634.clone()), &*(Arc::<str>::from(": no initial state")));
x_679 = { let mut __t = x_673; let __v = t_678; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_680 = x_679;
} else {
r_680 = x_673;
}
x_681 = r_680;
t_682 = k_std_set_empty_f00da84b();
t_683 = a0.f_1.clone();
x_684 = Tstrata_kernel_expr_TypeEnv { f_0: x_645.clone(), f_1: t_682, f_2: x_3.clone(), f_3: t_683 };
t_685 = t_628.f_4.clone();
t_686 = x_681;
t_688 = 0u64;
t_689 = (t_685.len() as u64);
'l_L_690: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_688) >= (t_689)) as u8)) != 0 {
break 'l_L_690;
} else {
}
t_687 = t_685[__nm_ix(t_688)].clone();
t_691 = t_687.f_3.clone();
{ let __nm_s = t_691;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_705 = t_686;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_692 = __f0.clone();
t_693 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_684.clone());
t_694 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_692, t_693);
{ let __nm_s = t_694;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_695 = __f0.clone();
r_703 = t_686;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_696 = __f0.clone();
t_697 = __nm_cat(&*(x_634.clone()), &*(Arc::<str>::from(".")));
t_698 = t_687.f_0.clone();
t_699 = __nm_cat(&*(t_697), &*(t_698));
t_700 = __nm_cat(&*(t_699), &*(Arc::<str>::from(": guard: ")));
t_701 = __nm_cat(&*(t_700), &*(v_696));
x_702 = { let mut __t = t_686; let __v = t_701; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_703 = x_702;
}
_ => {
__nm_trap();
}
}
}
x_704 = r_703;
r_705 = x_704;
}
_ => {
__nm_trap();
}
}
}
x_706 = r_705;
t_707 = t_687.f_4.clone();
t_708 = k_std_map_entries_72a575c4(t_707);
t_709 = x_706;
t_711 = 0u64;
t_712 = (t_708.len() as u64);
'l_L_713: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_711) >= (t_712)) as u8)) != 0 {
break 'l_L_713;
} else {
}
t_710 = t_708[__nm_ix(t_711)].clone();
t_714 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_715 = t_710.f_0.clone();
t_716 = k_std_map_has_e02d1ba1_u(t_714, x_645.clone(), t_715);
t_717 = ((t_716) ^ (1u8));
if (t_717) != 0 {
t_718 = __nm_cat(&*(x_634.clone()), &*(Arc::<str>::from(".")));
t_719 = t_687.f_0.clone();
t_720 = __nm_cat(&*(t_718), &*(t_719));
t_721 = __nm_cat(&*(t_720), &*(Arc::<str>::from(": sets unknown field ")));
t_722 = t_710.f_0.clone();
t_723 = t_722.f_0.clone();
t_724 = __nm_cat(&*(t_721), &*(t_723));
x_725 = { let mut __t = t_709; let __v = t_724; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_726 = x_725;
} else {
r_726 = t_709;
}
x_727 = r_726;
t_728 = t_710.f_0.clone();
t_729 = t_628.f_2.clone();
x_730 = k_strata_types_FieldId_eq_929a38f5_u(t_728, t_729);
t_743 = { let __c0 = t_628.f_0.clone(); let __c1 = t_628.f_1.clone(); let __c2 = t_710.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_731(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_744 = a0.f_7.clone();
t_745 = k_std_map_values_c92b1204(t_744);
t_746 = k_std_array_any_9f370724_u(t_743, t_745);
if (t_746) != 0 {
t_747 = __nm_cat(&*(x_634.clone()), &*(Arc::<str>::from(".")));
t_748 = t_687.f_0.clone();
t_749 = __nm_cat(&*(t_747), &*(t_748));
t_750 = __nm_cat(&*(t_749), &*(Arc::<str>::from(": sets ")));
t_751 = t_710.f_0.clone();
t_752 = t_751.f_0.clone();
t_753 = __nm_cat(&*(t_750), &*(t_752));
t_754 = __nm_cat(&*(t_753), &*(Arc::<str>::from(", the field of another workflow of ")));
t_755 = t_628.f_1.clone();
t_756 = t_755.f_0.clone();
t_757 = __nm_cat(&*(t_754), &*(t_756));
t_758 = __nm_cat(&*(t_757), &*(Arc::<str>::from(": a transition may not assign it")));
x_759 = { let mut __t = x_727; let __v = t_758; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_825 = x_759;
} else {
t_760 = t_710.f_1.clone();
{ let __nm_s = t_760;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_761 = __f0.clone();
{ let __nm_s = v_761;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_768 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_762 = __f0.clone();
r_768 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_763 = __f0.clone();
r_768 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_764 = __f0.clone();
r_768 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_765 = __f0.clone();
r_768 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_766 = __f0.clone();
r_768 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_767 = __f0.clone();
r_768 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_811 = r_768;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_769 = __f0.clone();
v_770 = __f1.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_771 = __f0.clone();
v_772 = __f1.clone();
v_773 = __f2.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_774 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_775 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_776 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_777 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_778 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_779 = __f0.clone();
v_780 = __f1.clone();
v_781 = __f2.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_782 = __f0.clone();
v_783 = __f1.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_784 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_785 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_786 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_787 = __f0.clone();
v_788 = __f1.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_789 = __f0.clone();
v_790 = __f1.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_791 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_792 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_793 = __f0.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_794 = __f0.clone();
v_795 = __f1.clone();
v_796 = __f2.clone();
v_797 = __f3.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_798 = __f0.clone();
v_799 = __f1.clone();
v_800 = __f2.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_801 = __f0.clone();
v_802 = __f1.clone();
v_803 = __f2.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_804 = __f0.clone();
v_805 = __f1.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_806 = __f0.clone();
v_807 = __f1.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_808 = __f0.clone();
v_809 = __f1.clone();
r_811 = 0u8;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_810 = __f0.clone();
r_811 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_812 = ((r_811) ^ (1u8));
t_813 = ((x_730) & (t_812));
if (t_813) != 0 {
t_814 = __nm_cat(&*(x_634.clone()), &*(Arc::<str>::from(".")));
t_815 = t_687.f_0.clone();
t_816 = __nm_cat(&*(t_814), &*(t_815));
t_817 = __nm_cat(&*(t_816), &*(Arc::<str>::from(": sets ")));
t_818 = t_710.f_0.clone();
t_819 = t_818.f_0.clone();
t_820 = __nm_cat(&*(t_817), &*(t_819));
t_821 = __nm_cat(&*(t_820), &*(Arc::<str>::from(" to a value that is not a string literal: a workflow field takes only a state written as a literal")));
x_822 = { let mut __t = x_727; let __v = t_821; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_823 = x_822;
} else {
r_823 = x_727;
}
x_824 = r_823;
r_825 = x_824;
}
x_826 = r_825;
t_827 = t_710.f_1.clone();
t_828 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_684.clone());
t_829 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_827, t_828);
{ let __nm_s = t_829;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_830 = __f0.clone();
r_842 = x_826;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_831 = __f0.clone();
t_832 = __nm_cat(&*(x_634.clone()), &*(Arc::<str>::from(".")));
t_833 = t_687.f_0.clone();
t_834 = __nm_cat(&*(t_832), &*(t_833));
t_835 = __nm_cat(&*(t_834), &*(Arc::<str>::from(": set ")));
t_836 = t_710.f_0.clone();
t_837 = t_836.f_0.clone();
t_838 = __nm_cat(&*(t_835), &*(t_837));
t_839 = __nm_cat(&*(t_838), &*(Arc::<str>::from(": ")));
t_840 = __nm_cat(&*(t_839), &*(v_831));
x_841 = { let mut __t = x_826; let __v = t_840; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_842 = x_841;
}
_ => {
__nm_trap();
}
}
}
x_843 = r_842;
if (x_730) != 0 {
t_844 = t_710.f_1.clone();
{ let __nm_s = t_844;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_845 = __f0.clone();
{ let __nm_s = v_845;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_872 = x_843;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_846 = __f0.clone();
r_872 = x_843;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_847 = __f0.clone();
r_872 = x_843;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_848 = __f0.clone();
t_849 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_850 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(t_628.clone());
t_851 = k_std_set_has_d3ea80de_u(t_849, t_850, v_848.clone());
t_852 = ((t_851) ^ (1u8));
if (t_852) != 0 {
t_853 = __nm_cat(&*(x_634.clone()), &*(Arc::<str>::from(".")));
t_854 = t_687.f_0.clone();
t_855 = __nm_cat(&*(t_853), &*(t_854));
t_856 = __nm_cat(&*(t_855), &*(Arc::<str>::from(": sets ")));
t_857 = t_710.f_0.clone();
t_858 = t_857.f_0.clone();
t_859 = __nm_cat(&*(t_856), &*(t_858));
t_860 = __nm_cat(&*(t_859), &*(Arc::<str>::from(" to ")));
t_861 = __nm_cat(&*(t_860), &*(v_848));
t_862 = __nm_cat(&*(t_861), &*(Arc::<str>::from(", which is not a state of the workflow ")));
t_863 = t_628.f_0.clone();
t_864 = t_863.f_0.clone();
t_865 = __nm_cat(&*(t_862), &*(t_864));
x_866 = { let mut __t = x_843; let __v = t_865; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_867 = x_866;
} else {
r_867 = x_843;
}
x_868 = r_867;
r_872 = x_868;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_869 = __f0.clone();
r_872 = x_843;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_870 = __f0.clone();
r_872 = x_843;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_871 = __f0.clone();
r_872 = x_843;
}
_ => {
__nm_trap();
}
}
}
x_873 = r_872;
r_916 = x_873;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_874 = __f0.clone();
v_875 = __f1.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_876 = __f0.clone();
v_877 = __f1.clone();
v_878 = __f2.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_879 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C4 => {
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C5 => {
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_880 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_881 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_882 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_883 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_884 = __f0.clone();
v_885 = __f1.clone();
v_886 = __f2.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_887 = __f0.clone();
v_888 = __f1.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_889 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_890 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_891 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_892 = __f0.clone();
v_893 = __f1.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_894 = __f0.clone();
v_895 = __f1.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_896 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_897 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_898 = __f0.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_899 = __f0.clone();
v_900 = __f1.clone();
v_901 = __f2.clone();
v_902 = __f3.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_903 = __f0.clone();
v_904 = __f1.clone();
v_905 = __f2.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_906 = __f0.clone();
v_907 = __f1.clone();
v_908 = __f2.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_909 = __f0.clone();
v_910 = __f1.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_911 = __f0.clone();
v_912 = __f1.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_913 = __f0.clone();
v_914 = __f1.clone();
r_916 = x_843;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_915 = __f0.clone();
r_916 = x_843;
}
_ => {
__nm_trap();
}
}
}
x_917 = r_916;
r_918 = x_917;
} else {
r_918 = x_843;
}
x_919 = r_918;
x_920 = x_919;
t_709 = x_920;
t_711 = (t_711).wrapping_add(1u64);
}
x_921 = t_709;
x_922 = x_921;
t_686 = x_922;
t_688 = (t_688).wrapping_add(1u64);
}
x_923 = t_686;
r_924 = x_923;
}
_ => {
__nm_trap();
}
}
}
x_925 = r_924;
t_627 = x_925;
t_629 = (t_629).wrapping_add(1u64);
}
x_926 = t_627;
x_927 = k_strata_kernel_computed_writer_problems_d8ad91fd_u(a0.clone(), x_926);
t_928 = a0.f_8.clone();
t_929 = k_std_map_values_2725ca6a(t_928);
t_930 = x_927;
t_932 = 0u64;
t_933 = (t_929.len() as u64);
'l_L_934: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_932) >= (t_933)) as u8)) != 0 {
break 'l_L_934;
} else {
}
t_931 = t_929[__nm_ix(t_932)].clone();
t_935 = t_931.f_0.clone();
t_936 = t_935.f_0.clone();
x_937 = __nm_cat(&*(Arc::<str>::from("query ")), &*(t_936));
t_938 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_939 = a0.f_1.clone();
t_940 = t_931.f_1.clone();
t_941 = k_std_map_get_72d7be2b_u(t_938, t_939, t_940);
{ let __nm_s = t_941;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_942 = __nm_cat(&*(x_937), &*(Arc::<str>::from(": unknown object type ")));
t_943 = t_931.f_1.clone();
t_944 = t_943.f_0.clone();
t_945 = __nm_cat(&*(t_942), &*(t_944));
x_946 = { let mut __t = t_930; let __v = t_945; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_985 = x_946;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_947 = __f0.clone();
x_948 = v_947.f_2.clone();
t_949 = t_931.f_3.clone();
t_950 = a0.f_1.clone();
x_951 = Tstrata_kernel_expr_TypeEnv { f_0: x_948, f_1: t_949, f_2: x_3.clone(), f_3: t_950 };
t_952 = t_931.f_2.clone();
{ let __nm_s = t_952;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_963 = t_930;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_953 = __f0.clone();
t_954 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_951.clone());
t_955 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_953, t_954);
{ let __nm_s = t_955;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_956 = __f0.clone();
r_961 = t_930;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_957 = __f0.clone();
t_958 = __nm_cat(&*(x_937.clone()), &*(Arc::<str>::from(": filter: ")));
t_959 = __nm_cat(&*(t_958), &*(v_957));
x_960 = { let mut __t = t_930; let __v = t_959; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_961 = x_960;
}
_ => {
__nm_trap();
}
}
}
x_962 = r_961;
r_963 = x_962;
}
_ => {
__nm_trap();
}
}
}
x_964 = r_963;
t_965 = t_931.f_4.clone();
t_966 = x_964;
t_968 = 0u64;
t_969 = (t_965.len() as u64);
'l_L_970: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_968) >= (t_969)) as u8)) != 0 {
break 'l_L_970;
} else {
}
t_967 = t_965[__nm_ix(t_968)].clone();
t_971 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_972 = t_967.f_0.clone();
x_973 = Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C1(t_971, t_972)) };
t_974 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_951.clone());
t_975 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(x_973, t_974);
{ let __nm_s = t_975;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_976 = __f0.clone();
r_981 = t_966;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_977 = __f0.clone();
t_978 = __nm_cat(&*(x_937.clone()), &*(Arc::<str>::from(": order: ")));
t_979 = __nm_cat(&*(t_978), &*(v_977));
x_980 = { let mut __t = t_966; let __v = t_979; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_981 = x_980;
}
_ => {
__nm_trap();
}
}
}
x_982 = r_981;
x_983 = x_982;
t_966 = x_983;
t_968 = (t_968).wrapping_add(1u64);
}
x_984 = t_966;
r_985 = x_984;
}
_ => {
__nm_trap();
}
}
}
x_986 = r_985;
t_930 = x_986;
t_932 = (t_932).wrapping_add(1u64);
}
x_987 = t_930;
t_988 = a0.f_9.clone();
t_989 = k_std_map_values_24f5f66b(t_988);
t_990 = k_std_set_empty_f00da84b();
t_991 = Tstd_Tuple2_ef805bd5 { f_0: x_987, f_1: t_990 };
t_992 = t_991;
t_994 = 0u64;
t_995 = (t_989.len() as u64);
'l_L_996: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_994) >= (t_995)) as u8)) != 0 {
break 'l_L_996;
} else {
}
t_993 = t_989[__nm_ix(t_994)].clone();
t_997 = t_993.f_0.clone();
t_998 = t_997.f_0.clone();
x_999 = __nm_cat(&*(Arc::<str>::from("view ")), &*(t_998));
t_1000 = t_993.f_1.clone();
t_1001 = k_std_str_starts_with_27c40306_u(t_1000, Arc::<str>::from("/"));
t_1002 = ((t_1001) ^ (1u8));
if (t_1002) != 0 {
t_1003 = t_992.f_0.clone();
t_1004 = __nm_cat(&*(x_999.clone()), &*(Arc::<str>::from(": route must start with /")));
x_1005 = { let mut __t = t_1003; let __v = t_1004; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1006 = x_1005;
} else {
r_1006 = t_992.f_0.clone();
}
x_1007 = r_1006;
t_1008 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1009 = t_992.f_1.clone();
t_1010 = t_993.f_1.clone();
t_1011 = k_std_set_has_d3ea80de_u(t_1008, t_1009, t_1010);
if (t_1011) != 0 {
t_1012 = __nm_cat(&*(x_999.clone()), &*(Arc::<str>::from(": route ")));
t_1013 = t_993.f_1.clone();
t_1014 = __nm_cat(&*(t_1012), &*(t_1013));
t_1015 = __nm_cat(&*(t_1014), &*(Arc::<str>::from(" is already taken")));
x_1016 = { let mut __t = x_1007; let __v = t_1015; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1017 = x_1016;
} else {
r_1017 = x_1007;
}
x_1018 = r_1017;
t_1019 = t_993.f_3.clone();
t_1020 = k_std_map_entries_c42aab45(t_1019);
t_1021 = x_1018;
t_1023 = 0u64;
t_1024 = (t_1020.len() as u64);
'l_L_1025: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1023) >= (t_1024)) as u8)) != 0 {
break 'l_L_1025;
} else {
}
t_1022 = t_1020[__nm_ix(t_1023)].clone();
t_1026 = t_1022.f_1.clone();
t_1027 = __nm_cat(&*(x_999.clone()), &*(Arc::<str>::from(".")));
t_1028 = t_1022.f_0.clone();
x_1029 = __nm_cat(&*(t_1027), &*(t_1028));
t_1030 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1031 = a0.f_8.clone();
t_1032 = t_1026.f_0.clone();
t_1033 = k_std_map_get_44a7418e_u(t_1030, t_1031, t_1032);
{ let __nm_s = t_1033;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_1034 = __nm_cat(&*(x_1029), &*(Arc::<str>::from(": unknown query ")));
t_1035 = t_1026.f_0.clone();
t_1036 = t_1035.f_0.clone();
t_1037 = __nm_cat(&*(t_1034), &*(t_1036));
x_1038 = { let mut __t = t_1021; let __v = t_1037; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1226 = x_1038;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_1039 = __f0.clone();
x_1040 = v_1039.f_3.clone();
x_1041 = v_1039.f_1.clone();
t_1042 = t_1026.f_1.clone();
t_1043 = k_std_map_entries_1d1ceaac(t_1042);
t_1044 = t_1021;
t_1046 = 0u64;
t_1047 = (t_1043.len() as u64);
'l_L_1048: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1046) >= (t_1047)) as u8)) != 0 {
break 'l_L_1048;
} else {
}
t_1045 = t_1043[__nm_ix(t_1046)].clone();
t_1049 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1050 = t_1045.f_0.clone();
t_1051 = k_std_set_has_d3ea80de_u(t_1049, x_1040.clone(), t_1050);
t_1052 = ((t_1051) ^ (1u8));
if (t_1052) != 0 {
t_1053 = __nm_cat(&*(x_1029.clone()), &*(Arc::<str>::from(": query has no parameter ")));
t_1054 = t_1045.f_0.clone();
t_1055 = __nm_cat(&*(t_1053), &*(t_1054));
x_1056 = { let mut __t = t_1044; let __v = t_1055; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1057 = x_1056;
} else {
r_1057 = t_1044;
}
x_1058 = r_1057;
t_1059 = t_1045.f_1.clone();
{ let __nm_s = t_1059;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_1060 = __f0.clone();
r_1073 = x_1058;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_1061 = __f0.clone();
r_1073 = x_1058;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_1062 = __f0.clone();
r_1073 = x_1058;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_1063 = __f0.clone();
v_1064 = __f1.clone();
r_1073 = x_1058;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_1065 = __f0.clone();
t_1066 = k_strata_kernel_settings_view_argument_pro_ad5724a0_u(a0.clone(), v_1065);
{ let __nm_s = t_1066;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1071 = x_1058;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1067 = __f0.clone();
t_1068 = __nm_cat(&*(x_1029.clone()), &*(Arc::<str>::from(": ")));
t_1069 = __nm_cat(&*(t_1068), &*(v_1067));
x_1070 = { let mut __t = x_1058; let __v = t_1069; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1071 = x_1070;
}
_ => {
__nm_trap();
}
}
}
x_1072 = r_1071;
r_1073 = x_1072;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_1073 = x_1058;
}
_ => {
__nm_trap();
}
}
}
x_1074 = r_1073;
t_1075 = t_1045.f_1.clone();
{ let __nm_s = t_1075;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_1076 = __f0.clone();
r_1118 = x_1074;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_1077 = __f0.clone();
r_1118 = x_1074;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_1078 = __f0.clone();
r_1118 = x_1074;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_1079 = __f0.clone();
v_1080 = __f1.clone();
t_1081 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1082 = t_993.f_3.clone();
t_1083 = k_std_map_get_ab55f9eb_u(t_1081, t_1082, v_1079.clone());
{ let __nm_s = t_1083;
match &*__nm_s.v {
__nm_Tstd_Option_52fe7aae::C0 => {
t_1084 = __nm_cat(&*(x_1029.clone()), &*(Arc::<str>::from(": unknown section ")));
t_1085 = __nm_cat(&*(t_1084), &*(v_1079));
x_1086 = { let mut __t = x_1074; let __v = t_1085; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1115 = x_1086;
}
__nm_Tstd_Option_52fe7aae::C1(__f0) => {
v_1087 = __f0.clone();
t_1088 = v_1087.f_4.clone();
t_1089 = ((t_1088) ^ (1u8));
if (t_1089) != 0 {
t_1090 = __nm_cat(&*(x_1029.clone()), &*(Arc::<str>::from(": section ")));
t_1091 = __nm_cat(&*(t_1090), &*(v_1079));
t_1092 = __nm_cat(&*(t_1091), &*(Arc::<str>::from(" is not single")));
x_1093 = { let mut __t = x_1074; let __v = t_1092; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1112 = x_1093;
} else {
t_1102 = { (Arc::new(move |_a0: Tstrata_types_ArgSource| -> u8 { k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_1094(_a0) }) as Arc<dyn Fn(Tstrata_types_ArgSource) -> u8>) };
t_1103 = v_1087.f_1.clone();
t_1104 = k_std_map_values_9d67bb69(t_1103);
t_1105 = k_std_array_any_354c1bc1_u(t_1102, t_1104);
if (t_1105) != 0 {
t_1106 = __nm_cat(&*(x_1029.clone()), &*(Arc::<str>::from(": section ")));
t_1107 = __nm_cat(&*(t_1106), &*(v_1079));
t_1108 = __nm_cat(&*(t_1107), &*(Arc::<str>::from(" itself depends on a section")));
x_1109 = { let mut __t = x_1074; let __v = t_1108; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1110 = x_1109;
} else {
r_1110 = x_1074;
}
x_1111 = r_1110;
r_1112 = x_1111;
}
x_1113 = r_1112;
x_1114 = x_1113;
r_1115 = x_1114;
}
_ => {
__nm_trap();
}
}
}
x_1116 = r_1115;
r_1118 = x_1116;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_1117 = __f0.clone();
r_1118 = x_1074;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_1118 = x_1074;
}
_ => {
__nm_trap();
}
}
}
x_1119 = r_1118;
x_1120 = x_1119;
t_1044 = x_1120;
t_1046 = (t_1046).wrapping_add(1u64);
}
x_1121 = t_1044;
t_1122 = t_1026.f_6.clone();
{ let __nm_s = t_1122;
match &*__nm_s.v {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_1143 = x_1121;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_1123 = __f0.clone();
t_1124 = k_std_map_entries_9d6fd27b(v_1123);
t_1125 = x_1121;
t_1127 = 0u64;
t_1128 = (t_1124.len() as u64);
'l_L_1129: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1127) >= (t_1128)) as u8)) != 0 {
break 'l_L_1129;
} else {
}
t_1126 = t_1124[__nm_ix(t_1127)].clone();
t_1130 = t_1126.f_1.clone();
t_1131 = __nm_cat(&*(x_1029.clone()), &*(Arc::<str>::from(".mark ")));
t_1132 = t_1126.f_0.clone();
x_1133 = __nm_cat(&*(t_1131), &*(t_1132));
t_1134 = t_1130.f_0.clone();
t_1135 = t_1130.f_1.clone();
t_1136 = t_1130.f_2.clone();
t_1137 = t_1130.f_3.clone();
t_1138 = Tstd_Tuple4_4e479f68 { f_0: t_1134, f_1: t_1135, f_2: t_1136, f_3: t_1137 };
x_1139 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(a0.clone(), x_1133, x_1041.clone(), t_1138, 1u8, t_1125);
x_1140 = x_1139;
x_1141 = x_1140;
t_1125 = x_1141;
t_1127 = (t_1127).wrapping_add(1u64);
}
x_1142 = t_1125;
r_1143 = x_1142;
}
_ => {
__nm_trap();
}
}
}
x_1144 = r_1143;
t_1145 = t_1026.f_7.clone();
{ let __nm_s = t_1145;
match &*__nm_s.v {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_1166 = x_1144;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_1146 = __f0.clone();
t_1147 = k_std_map_entries_45c2102e(v_1146);
t_1148 = x_1144;
t_1150 = 0u64;
t_1151 = (t_1147.len() as u64);
'l_L_1152: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1150) >= (t_1151)) as u8)) != 0 {
break 'l_L_1152;
} else {
}
t_1149 = t_1147[__nm_ix(t_1150)].clone();
t_1153 = t_1149.f_1.clone();
t_1154 = __nm_cat(&*(x_1029.clone()), &*(Arc::<str>::from(".join ")));
t_1155 = t_1149.f_0.clone();
x_1156 = __nm_cat(&*(t_1154), &*(t_1155));
t_1157 = t_1153.f_0.clone();
t_1158 = t_1153.f_1.clone();
t_1159 = t_1153.f_2.clone();
t_1160 = t_1153.f_3.clone();
t_1161 = Tstd_Tuple4_4e479f68 { f_0: t_1157, f_1: t_1158, f_2: t_1159, f_3: t_1160 };
x_1162 = k_strata_kernel_aggregates_row_lookup_prob_f74e04e1_u(a0.clone(), x_1156, x_1041.clone(), t_1161, 0u8, t_1148);
x_1163 = x_1162;
x_1164 = x_1163;
t_1148 = x_1164;
t_1150 = (t_1150).wrapping_add(1u64);
}
x_1165 = t_1148;
r_1166 = x_1165;
}
_ => {
__nm_trap();
}
}
}
x_1167 = r_1166;
t_1168 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1169 = a0.f_1.clone();
t_1170 = k_std_map_get_72d7be2b_u(t_1168, t_1169, x_1041);
{ let __nm_s = t_1170;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_1224 = x_1167;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_1171 = __f0.clone();
t_1172 = t_1026.f_2.clone();
t_1173 = x_1167;
t_1175 = 0u64;
t_1176 = (t_1172.len() as u64);
'l_L_1177: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1175) >= (t_1176)) as u8)) != 0 {
break 'l_L_1177;
} else {
}
t_1174 = t_1172[__nm_ix(t_1175)].clone();
t_1178 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1179 = v_1171.f_2.clone();
t_1180 = k_std_map_get_57f6cd71_u(t_1178, t_1179, t_1174.clone());
{ let __nm_s = t_1180;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_1186 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1181 = __f0.clone();
t_1182 = v_1181.f_2.clone();
t_1183 = k_strata_kernel_types_FieldType_ref_target_01044950(t_1182);
{ let __nm_s = t_1183;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_1185 = 0u8;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_1184 = __f0.clone();
r_1185 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_1186 = r_1185;
}
_ => {
__nm_trap();
}
}
}
t_1187 = ((r_1186) ^ (1u8));
if (t_1187) != 0 {
t_1188 = __nm_cat(&*(x_1029.clone()), &*(Arc::<str>::from(": ")));
t_1189 = t_1174.f_0.clone();
t_1190 = __nm_cat(&*(t_1188), &*(t_1189));
t_1191 = __nm_cat(&*(t_1190), &*(Arc::<str>::from(" is not a reference field")));
x_1192 = { let mut __t = t_1173; let __v = t_1191; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1193 = x_1192;
} else {
r_1193 = t_1173;
}
x_1194 = r_1193;
t_1173 = x_1194;
t_1175 = (t_1175).wrapping_add(1u64);
}
x_1195 = t_1173;
t_1196 = t_1026.f_3.clone();
t_1197 = x_1195;
t_1199 = 0u64;
t_1200 = (t_1196.len() as u64);
'l_L_1201: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1199) >= (t_1200)) as u8)) != 0 {
break 'l_L_1201;
} else {
}
t_1198 = t_1196[__nm_ix(t_1199)].clone();
t_1202 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1203 = v_1171.f_2.clone();
t_1204 = k_std_map_get_57f6cd71_u(t_1202, t_1203, t_1198.clone());
{ let __nm_s = t_1204;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_1214 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1205 = __f0.clone();
t_1206 = v_1205.f_2.clone();
{ let __nm_s = t_1206;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_1213 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_1213 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_1213 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_1213 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_1207 = __f0.clone();
v_1208 = __f1.clone();
r_1213 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_1209 = __f0.clone();
r_1213 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_1210 = __f0.clone();
v_1211 = __f1.clone();
v_1212 = __f2.clone();
r_1213 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_1213 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_1214 = r_1213;
}
_ => {
__nm_trap();
}
}
}
t_1215 = ((r_1214) ^ (1u8));
if (t_1215) != 0 {
t_1216 = __nm_cat(&*(x_1029.clone()), &*(Arc::<str>::from(": ")));
t_1217 = t_1198.f_0.clone();
t_1218 = __nm_cat(&*(t_1216), &*(t_1217));
t_1219 = __nm_cat(&*(t_1218), &*(Arc::<str>::from(" is not a string field")));
x_1220 = { let mut __t = t_1197; let __v = t_1219; __nm_push("strata.kernel.schema.TenantSchema.problems", &mut __t, __v); __t };
r_1221 = x_1220;
} else {
r_1221 = t_1197;
}
x_1222 = r_1221;
t_1197 = x_1222;
t_1199 = (t_1199).wrapping_add(1u64);
}
x_1223 = t_1197;
r_1224 = x_1223;
}
_ => {
__nm_trap();
}
}
}
x_1225 = r_1224;
r_1226 = x_1225;
}
_ => {
__nm_trap();
}
}
}
x_1227 = r_1226;
x_1228 = x_1227;
t_1021 = x_1228;
t_1023 = (t_1023).wrapping_add(1u64);
}
x_1229 = t_1021;
t_1230 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1231 = t_992.f_1.clone();
t_1232 = t_993.f_1.clone();
t_1233 = k_std_set_insert_9d1a40e7_u(t_1230, t_1231, t_1232);
t_992 = Tstd_Tuple2_ef805bd5 { f_0: x_1229, f_1: t_1233 };
t_994 = (t_994).wrapping_add(1u64);
}
x_1234 = t_992.f_0.clone();
t_1235 = a0.f_1.clone();
t_1236 = k_std_map_values_0e7cc881(t_1235);
t_1237 = x_1234;
t_1239 = 0u64;
t_1240 = (t_1236.len() as u64);
'l_L_1241: loop {
__nm_tick("strata.kernel.schema.TenantSchema.problems");
if ((((t_1239) >= (t_1240)) as u8)) != 0 {
break 'l_L_1241;
} else {
}
t_1238 = t_1236[__nm_ix(t_1239)].clone();
x_1242 = k_strata_kernel_definitions_unique_problem_c2f2131d_u(t_1238, t_1237);
t_1237 = x_1242;
t_1239 = (t_1239).wrapping_add(1u64);
}
x_1243 = t_1237;
x_1244 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u(a0.clone(), x_3.clone(), x_1243);
x_1245 = k_strata_kernel_definitions_automation_pro_12d527e1_u(a0.clone(), x_3.clone(), x_1244);
x_1246 = k_strata_kernel_definitions_operation_prob_0777cbb4_u(a0.clone(), x_3, x_1245);
x_1247 = k_strata_kernel_aggregates_problems_17b05020_u(a0.clone(), x_1246);
x_1248 = k_strata_kernel_settings_definition_proble_3256fd2f_u(a0.clone(), x_1247);
x_1249 = k_strata_kernel_capabilities_declaration_p_9ea03c70_u(a0.clone(), x_1248);
x_1250 = k_strata_kernel_holds_problems_9f278cba_u(a0.clone(), x_1249);
x_1251 = k_strata_kernel_duties_problems_53753172_u(a0.clone(), x_1250);
x_1252 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u(a0.clone(), x_1251);
x_1253 = k_strata_kernel_object_meta_problems_6349296e_u(a0.clone(), x_1252);
x_1254 = k_strata_kernel_search_problems_833baaed_u(a0.clone(), x_1253);
x_1255 = k_strata_kernel_templates_problems_ca8fa7cd_u(a0.clone(), x_1254);
x_1256 = k_strata_kernel_products_problems_8aa5d983_u(a0.clone(), x_1255);
x_1257 = k_strata_kernel_ui_problems_8fa4825d_u(a0, x_1256);
return x_1257;
}

pub fn k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstrata_types_WorkflowDef>> {
let mut t_3: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>);
let mut t_4: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
t_3 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_4 = a0.f_7.clone();
t_5 = k_std_map_values_c92b1204(t_4);
return k_std_array_filter_7fd3ab8b_u(t_3, t_5);
}

pub fn k_strata_kernel_schema_TenantSchema_workfl_9b00cdb7_u_l_0(mut cp_2: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_WorkflowDef) -> u8 {
let mut t_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_1 = a0.f_1.clone();
return k_strata_types_ObjectTypeId_eq_ee014195_u(t_1, cp_2);
}

pub fn k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(mut a0: u8) -> Big {
return Big::S(20i64);
}

pub fn k_strata_kernel_search_problems_833baaed_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Big = Big::default();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_30: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_31: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut x_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_38: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_39: u8 = 0u8;
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_48: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut v_52: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_53: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_54: u8 = 0u8;
let mut t_55: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut r_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_64: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_65: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut r_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_77: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut x_78: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut r_79: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = a1;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.search.problems");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.clone();
x_8 = t_7.f_0.clone();
t_9 = t_3.f_9.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_a1c65d1b::C0 => {
r_79 = t_2;
}
__nm_Tstd_Option_a1c65d1b::C1(__f0) => {
v_10 = __f0.clone();
x_11 = __nm_bofu((((v_10.len() as u64)) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(x_11.clone(), t_12);
if (t_13) != 0 {
t_14 = __nm_cat(&*(x_8.clone()), &*(Arc::<str>::from(": a searchable declaration names a field")));
r_15 = { let mut __t = t_2; let __v = t_14; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_15 = t_2;
}
x_16 = r_15;
t_17 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_18 = __nm_blt(t_17, x_11.clone());
if (t_18) != 0 {
t_19 = __nm_bdec(x_11);
t_20 = k_strata_kernel_search_MAX_SEARCHABLE_FIEL_83e32d6a(0u8);
t_21 = __nm_bdec(t_20);
t_22 = __nm_cat(&*(Arc::<str>::from(" searchable fields, more than the maximum of ")), &*(t_21));
t_23 = __nm_cat(&*(t_19), &*(t_22));
t_24 = __nm_cat(&*(Arc::<str>::from(": ")), &*(t_23));
t_25 = __nm_cat(&*(x_8.clone()), &*(t_24));
t_26 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_25));
r_27 = { let mut __t = x_16; let __v = t_26; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_27 = x_16;
}
x_28 = r_27;
t_29 = k_std_set_empty_2e508217();
t_30 = Tstd_Tuple2_bf336508 { f_0: t_29, f_1: x_28 };
t_31 = t_30;
t_33 = 0u64;
t_34 = (v_10.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.search.problems");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = v_10[__nm_ix(t_33)].clone();
x_36 = t_32.f_0.clone();
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_38 = t_31.f_0.clone();
x_39 = k_std_set_has_f402d93c_u(t_37, t_38, t_32.clone());
if (x_39) != 0 {
t_40 = t_31.f_1.clone();
t_41 = __nm_cat(&*(x_36.clone()), &*(Arc::<str>::from(" is named twice")));
t_42 = __nm_cat(&*(Arc::<str>::from(": searchable field ")), &*(t_41));
t_43 = __nm_cat(&*(x_8.clone()), &*(t_42));
r_44 = { let mut __t = t_40; let __v = t_43; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_44 = t_31.f_1.clone();
}
x_45 = r_44;
t_46 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_47 = t_3.f_2.clone();
x_48 = k_std_map_get_57f6cd71_u(t_46, t_47, t_32.clone());
{ let __nm_s = x_48;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_49 = __nm_cat(&*(x_36), &*(Arc::<str>::from(" is not a field")));
t_50 = __nm_cat(&*(Arc::<str>::from(": searchable field ")), &*(t_49));
t_51 = __nm_cat(&*(x_8.clone()), &*(t_50));
r_73 = { let mut __t = x_45; let __v = t_51; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_52 = __f0.clone();
t_53 = v_52.f_2.clone();
x_54 = k_strata_kernel_search_text_like_31815e69(t_53);
t_55 = v_52.f_2.clone();
x_56 = k_strata_kernel_types_FieldType_name_f8696b0f(t_55);
if (x_54) != 0 {
r_62 = x_45;
} else {
t_57 = __nm_cat(&*(x_56), &*(Arc::<str>::from(" is not text")));
t_58 = __nm_cat(&*(Arc::<str>::from(" of type ")), &*(t_57));
t_59 = __nm_cat(&*(x_36.clone()), &*(t_58));
t_60 = __nm_cat(&*(Arc::<str>::from(": searchable field ")), &*(t_59));
t_61 = __nm_cat(&*(x_8.clone()), &*(t_60));
r_62 = { let mut __t = x_45; let __v = t_61; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
}
x_63 = r_62;
t_64 = v_52.f_7.clone();
{ let __nm_s = t_64;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_72 = x_63;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_65 = __f0.clone();
t_66 = v_65.f_2.clone();
t_67 = ((t_66) ^ (1u8));
if (t_67) != 0 {
t_68 = __nm_cat(&*(x_36), &*(Arc::<str>::from(" is personal and its declaration is not searchable (D-6585)")));
t_69 = __nm_cat(&*(Arc::<str>::from(": searchable field ")), &*(t_68));
t_70 = __nm_cat(&*(x_8.clone()), &*(t_69));
r_71 = { let mut __t = x_63; let __v = t_70; __nm_push("strata.kernel.search.problems", &mut __t, __v); __t };
} else {
r_71 = x_63;
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
x_74 = r_73;
t_75 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_76 = t_31.f_0.clone();
t_77 = k_std_set_insert_7629e770_u(t_75, t_76, t_32);
t_31 = Tstd_Tuple2_bf336508 { f_0: t_77, f_1: x_74 };
t_33 = (t_33).wrapping_add(1u64);
}
x_78 = t_31;
r_79 = x_78.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
t_2 = r_79;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_search_text_like_31815e69(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_7: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = v_2;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_9 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_9;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_settings_overrides_of_40b54414_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> Arc<Vec<Tstrata_types_SettingOverride>> {
let mut t_0: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_1: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingOverride| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8>);
let mut t_6: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
let mut r_8: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_8 = Arc::new(Vec::<Tstrata_types_SettingOverride>::new());
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_1 = __f0.clone();
t_5 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_SettingOverride| -> u8 { k_strata_kernel_settings_overrides_of_40b54414_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingOverride) -> u8>) };
t_6 = v_1.f_0.clone();
t_7 = k_std_map_values_b3d83791(t_6);
r_8 = k_std_array_filter_2c63bb01_u(t_5, t_7);
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_settings_overrides_of_40b54414_u_l_2(mut cp_4: Tstrata_types_SettingId, mut a0: Tstrata_types_SettingOverride) -> u8 {
let mut t_3: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
t_3 = a0.f_0.clone();
return k_strata_types_SettingId_eq_2c123bba_u(t_3, cp_4);
}

pub fn k_strata_kernel_settings_schema_change_eff_ad8477e8_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstrata_types_Result_7e8a13cb {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_3: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_4: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_5: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut t_6: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut t_7: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut t_8: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut v_12: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_17: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_18: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_19: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_20: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_25: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_26: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_27: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_28: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_31: Arc<str> = Arc::<str>::from("");
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_34: u8 = 0u8;
let mut t_35: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_37: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_38: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_39: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_40: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_45: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_46: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_47: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_48: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_53: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_54: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_55: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_56: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_58: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_59: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_61: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_62: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_63: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_64: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_65: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_68: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_69: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_70: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_71: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_72: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_76: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_77: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_78: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_79: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_80: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_81: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_82: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_83: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_84: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_85: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_86: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_87: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_90: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_91: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_92: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_93: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_94: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_95: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_96: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_97: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_98: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_99: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_100: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_101: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_102: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_103: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_104: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_105: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_106: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_107: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_108: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_110: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_111: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_112: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_113: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_114: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_115: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_117: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_118: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_119: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_120: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_121: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_122: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_124: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_125: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_126: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_127: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_128: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_129: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_130: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_131: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_132: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_133: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_134: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_135: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_136: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_137: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_139: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_140: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_141: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_142: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_143: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_144: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_145: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_146: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_147: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_148: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_149: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_150: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_151: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_153: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_154: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_155: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_156: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_157: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_158: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_159: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_160: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_161: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_162: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_163: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_164: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_165: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_166: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_167: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_168: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_169: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_170: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_171: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_172: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_173: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_174: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_175: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_176: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_177: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_178: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_179: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_181: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_182: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_183: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_184: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_185: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_186: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_187: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_188: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_189: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_190: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_191: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_192: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_193: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_194: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut x_195: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_196: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut x_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_199: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_200: Tstd_Option_8996bc76 = Tstd_Option_8996bc76::__nm_zero();
let mut t_201: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_202: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_203: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_204: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut r_206: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_207: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_208: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_209: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_210: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_211: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_212: u8 = 0u8;
let mut t_213: u8 = 0u8;
let mut t_214: Big = Big::default();
let mut t_215: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
let mut t_216: Big = Big::default();
let mut t_217: u8 = 0u8;
let mut t_218: u8 = 0u8;
let mut v_219: Arc<str> = Arc::<str>::from("");
let mut t_220: u8 = 0u8;
let mut t_221: u8 = 0u8;
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut r_229: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_230: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_231: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_232: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_233: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_234: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_235: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_236: u64 = 0u64;
let mut r_237: u64 = 0u64;
let mut x_238: u64 = 0u64;
let mut t_239: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_240: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut x_241: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_242: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_243: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_244: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut x_247: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_248: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_249: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_250: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_251: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_252: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_253: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_254: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_255: Arc<str> = Arc::<str>::from("");
let mut r_256: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut v_257: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_258: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_259: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_260: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_261: u64 = 0u64;
let mut r_262: u64 = 0u64;
let mut x_263: u64 = 0u64;
let mut t_264: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_265: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut x_266: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_267: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_268: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_269: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut x_272: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_273: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_274: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_275: u8 = 0u8;
let mut t_276: Arc<Vec<Tstrata_types_SettingOverride>> = Arc::new(Vec::new());
let mut t_277: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_278: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_279: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut t_280: u64 = 0u64;
let mut t_281: u64 = 0u64;
let mut t_283: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_284: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut r_287: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_288: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_289: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_290: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_291: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_292: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_293: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_294: u8 = 0u8;
let mut t_295: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_296: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut r_297: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_298: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_299: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_300: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_301: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_302: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_303: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_304: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_305: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_306: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_307: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_308: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_309: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_310: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_311: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_312: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_313: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_314: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_315: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_316: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_317: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_318: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_319: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_320: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_321: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_322: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_323: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_324: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_325: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_326: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_327: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_328: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_329: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_330: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_331: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_332: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_333: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_334: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_335: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_336: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_337: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_338: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_339: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_340: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_341: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_342: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_343: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_344: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_345: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_346: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_347: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_348: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_349: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_350: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_351: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_352: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_353: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_354: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_355: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_356: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_357: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_358: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_359: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_360: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_361: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_362: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_363: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_364: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_365: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_366: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_367: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_368: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_369: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_370: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_371: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_372: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_373: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_374: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_375: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_376: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_377: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_378: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_379: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_380: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_381: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_382: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_383: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_384: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_385: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_386: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_387: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_388: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_389: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_390: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_391: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_392: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_393: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_394: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_395: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_396: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_397: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_398: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_399: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_400: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_401: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_402: u8 = 0u8;
let mut t_403: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_404: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_405: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_406: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_407: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_408: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_409: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_410: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_411: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_412: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_413: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_414: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_415: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_416: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_417: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_418: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_419: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_420: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_421: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_422: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_423: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_424: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_425: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_426: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_427: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_428: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_429: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_430: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_431: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_432: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_433: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_434: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_435: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_436: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_437: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_438: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_439: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_440: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_441: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_442: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_443: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_444: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_445: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_446: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_447: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_448: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_449: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_450: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_451: Arc<str> = Arc::<str>::from("");
let mut t_452: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_453: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_454: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_455: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_456: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_457: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_458: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_459: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_460: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_461: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_462: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_463: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_464: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_465: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_466: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_467: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_468: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_469: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_470: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_471: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_472: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_473: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_474: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_475: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_476: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_477: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_478: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_479: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_480: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_481: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_482: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_483: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_484: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_485: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_486: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_487: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_488: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_489: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_490: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_491: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_492: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_493: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_494: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_495: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_496: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_497: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_498: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_499: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_500: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_501: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_502: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_503: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_504: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_505: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_506: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_507: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_508: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_509: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_510: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_511: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_512: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_513: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_514: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_515: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_516: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_517: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_518: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_519: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_520: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_521: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_522: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_523: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_524: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_525: Arc<str> = Arc::<str>::from("");
let mut v_526: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_527: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_528: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_529: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_530: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_531: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_532: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_533: Arc<str> = Arc::<str>::from("");
let mut t_534: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_535: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_536: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_537: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_538: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_539: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_540: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_541: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_542: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_543: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_544: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_545: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_546: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_547: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_548: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_549: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_550: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_551: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_552: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_553: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_554: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_555: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_556: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_557: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_558: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_559: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_560: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut v_561: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_562: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_563: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_564: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_565: Tstd_Map_f6a619d7 = Tstd_Map_f6a619d7::__nm_zero();
let mut t_566: Tstd_Set_d0358b3b = Tstd_Set_d0358b3b::__nm_zero();
let mut t_567: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut r_568: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut v_569: Arc<str> = Arc::<str>::from("");
let mut r_570: Tstrata_types_Result_fc0e846d = Tstrata_types_Result_fc0e846d::__nm_zero();
let mut v_571: Tstd_Tuple5_e5fdf935 = Tstd_Tuple5_e5fdf935::__nm_zero();
let mut t_572: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_573: Arc<Vec<Tstd_Tuple2_b1f478a3>> = Arc::new(Vec::new());
let mut t_574: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_575: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_576: Tstd_Tuple2_b1f478a3 = Tstd_Tuple2_b1f478a3::__nm_zero();
let mut t_577: u64 = 0u64;
let mut t_578: u64 = 0u64;
let mut t_580: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_581: u64 = 0u64;
let mut t_582: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_583: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_584: Tstrata_kernel_settings_SchemaEffects = Tstrata_kernel_settings_SchemaEffects::__nm_zero();
let mut v_585: Arc<str> = Arc::<str>::from("");
let mut r_586: Tstrata_types_Result_7e8a13cb = Tstrata_types_Result_7e8a13cb::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_1 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_2 = k_std_map_empty_42b325fd();
t_3 = k_std_map_empty_7e58eb1a();
t_4 = k_std_set_empty_fb4c069a();
t_5 = Tstd_Tuple5_e5fdf935 { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
t_6 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_5)) };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a1[__nm_ix(t_9)].clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fc0e846d::C0(__f0) => {
v_12 = __f0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = v_12.f_0.clone();
t_16 = v_12.f_1.clone();
t_17 = v_12.f_2.clone();
t_18 = v_12.f_3.clone();
t_19 = v_12.f_4.clone();
t_20 = Tstd_Tuple5_e5fdf935 { f_0: t_15, f_1: t_16, f_2: t_17, f_3: t_18, f_4: t_19 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_20)) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
t_23 = v_12.f_0.clone();
t_24 = v_12.f_1.clone();
t_25 = v_12.f_2.clone();
t_26 = v_12.f_3.clone();
t_27 = v_12.f_4.clone();
t_28 = Tstd_Tuple5_e5fdf935 { f_0: t_23, f_1: t_24, f_2: t_25, f_3: t_26, f_4: t_27 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_28)) };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
v_33 = __f4.clone();
v_34 = __f5.clone();
t_35 = v_12.f_0.clone();
t_36 = v_12.f_1.clone();
t_37 = v_12.f_2.clone();
t_38 = v_12.f_3.clone();
t_39 = v_12.f_4.clone();
t_40 = Tstd_Tuple5_e5fdf935 { f_0: t_35, f_1: t_36, f_2: t_37, f_3: t_38, f_4: t_39 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_40)) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
t_43 = v_12.f_0.clone();
t_44 = v_12.f_1.clone();
t_45 = v_12.f_2.clone();
t_46 = v_12.f_3.clone();
t_47 = v_12.f_4.clone();
t_48 = Tstd_Tuple5_e5fdf935 { f_0: t_43, f_1: t_44, f_2: t_45, f_3: t_46, f_4: t_47 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_48)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
t_51 = v_12.f_0.clone();
t_52 = v_12.f_1.clone();
t_53 = v_12.f_2.clone();
t_54 = v_12.f_3.clone();
t_55 = v_12.f_4.clone();
t_56 = Tstd_Tuple5_e5fdf935 { f_0: t_51, f_1: t_52, f_2: t_53, f_3: t_54, f_4: t_55 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_56)) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
t_59 = v_12.f_0.clone();
t_60 = v_12.f_1.clone();
t_61 = v_12.f_2.clone();
t_62 = v_12.f_3.clone();
t_63 = v_12.f_4.clone();
t_64 = Tstd_Tuple5_e5fdf935 { f_0: t_59, f_1: t_60, f_2: t_61, f_3: t_62, f_4: t_63 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_64)) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_65 = __f0.clone();
t_66 = v_12.f_0.clone();
t_67 = v_12.f_1.clone();
t_68 = v_12.f_2.clone();
t_69 = v_12.f_3.clone();
t_70 = v_12.f_4.clone();
t_71 = Tstd_Tuple5_e5fdf935 { f_0: t_66, f_1: t_67, f_2: t_68, f_3: t_69, f_4: t_70 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_71)) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
t_74 = v_12.f_0.clone();
t_75 = v_12.f_1.clone();
t_76 = v_12.f_2.clone();
t_77 = v_12.f_3.clone();
t_78 = v_12.f_4.clone();
t_79 = Tstd_Tuple5_e5fdf935 { f_0: t_74, f_1: t_75, f_2: t_76, f_3: t_77, f_4: t_78 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_79)) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_80 = __f0.clone();
t_81 = v_12.f_0.clone();
t_82 = v_12.f_1.clone();
t_83 = v_12.f_2.clone();
t_84 = v_12.f_3.clone();
t_85 = v_12.f_4.clone();
t_86 = Tstd_Tuple5_e5fdf935 { f_0: t_81, f_1: t_82, f_2: t_83, f_3: t_84, f_4: t_85 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_86)) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_87 = __f0.clone();
t_88 = v_12.f_0.clone();
t_89 = v_12.f_1.clone();
t_90 = v_12.f_2.clone();
t_91 = v_12.f_3.clone();
t_92 = v_12.f_4.clone();
t_93 = Tstd_Tuple5_e5fdf935 { f_0: t_88, f_1: t_89, f_2: t_90, f_3: t_91, f_4: t_92 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_93)) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_94 = __f0.clone();
t_95 = v_12.f_0.clone();
t_96 = v_12.f_1.clone();
t_97 = v_12.f_2.clone();
t_98 = v_12.f_3.clone();
t_99 = v_12.f_4.clone();
t_100 = Tstd_Tuple5_e5fdf935 { f_0: t_95, f_1: t_96, f_2: t_97, f_3: t_98, f_4: t_99 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_100)) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_101 = __f0.clone();
t_102 = v_12.f_0.clone();
t_103 = v_12.f_1.clone();
t_104 = v_12.f_2.clone();
t_105 = v_12.f_3.clone();
t_106 = v_12.f_4.clone();
t_107 = Tstd_Tuple5_e5fdf935 { f_0: t_102, f_1: t_103, f_2: t_104, f_3: t_105, f_4: t_106 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_107)) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_108 = __f0.clone();
t_109 = v_12.f_0.clone();
t_110 = v_12.f_1.clone();
t_111 = v_12.f_2.clone();
t_112 = v_12.f_3.clone();
t_113 = v_12.f_4.clone();
t_114 = Tstd_Tuple5_e5fdf935 { f_0: t_109, f_1: t_110, f_2: t_111, f_3: t_112, f_4: t_113 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_114)) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_115 = __f0.clone();
t_116 = v_12.f_0.clone();
t_117 = v_12.f_1.clone();
t_118 = v_12.f_2.clone();
t_119 = v_12.f_3.clone();
t_120 = v_12.f_4.clone();
t_121 = Tstd_Tuple5_e5fdf935 { f_0: t_116, f_1: t_117, f_2: t_118, f_3: t_119, f_4: t_120 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_121)) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_122 = __f0.clone();
t_123 = v_12.f_0.clone();
t_124 = v_12.f_1.clone();
t_125 = v_12.f_2.clone();
t_126 = v_12.f_3.clone();
t_127 = v_12.f_4.clone();
t_128 = Tstd_Tuple5_e5fdf935 { f_0: t_123, f_1: t_124, f_2: t_125, f_3: t_126, f_4: t_127 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_128)) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_129 = __f0.clone();
t_130 = v_12.f_0.clone();
t_131 = v_12.f_1.clone();
t_132 = v_12.f_2.clone();
t_133 = v_12.f_3.clone();
t_134 = v_12.f_4.clone();
t_135 = Tstd_Tuple5_e5fdf935 { f_0: t_130, f_1: t_131, f_2: t_132, f_3: t_133, f_4: t_134 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_135)) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_136 = __f0.clone();
t_137 = v_12.f_0.clone();
t_138 = v_12.f_1.clone();
t_139 = v_12.f_2.clone();
t_140 = v_12.f_3.clone();
t_141 = v_12.f_4.clone();
t_142 = Tstd_Tuple5_e5fdf935 { f_0: t_137, f_1: t_138, f_2: t_139, f_3: t_140, f_4: t_141 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_142)) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_143 = __f0.clone();
t_144 = v_12.f_0.clone();
t_145 = v_12.f_1.clone();
t_146 = v_12.f_2.clone();
t_147 = v_12.f_3.clone();
t_148 = v_12.f_4.clone();
t_149 = Tstd_Tuple5_e5fdf935 { f_0: t_144, f_1: t_145, f_2: t_146, f_3: t_147, f_4: t_148 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_149)) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_150 = __f0.clone();
t_151 = v_12.f_0.clone();
t_152 = v_12.f_1.clone();
t_153 = v_12.f_2.clone();
t_154 = v_12.f_3.clone();
t_155 = v_12.f_4.clone();
t_156 = Tstd_Tuple5_e5fdf935 { f_0: t_151, f_1: t_152, f_2: t_153, f_3: t_154, f_4: t_155 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_156)) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_157 = __f0.clone();
t_158 = v_12.f_0.clone();
t_159 = v_12.f_1.clone();
t_160 = v_12.f_2.clone();
t_161 = v_12.f_3.clone();
t_162 = v_12.f_4.clone();
t_163 = Tstd_Tuple5_e5fdf935 { f_0: t_158, f_1: t_159, f_2: t_160, f_3: t_161, f_4: t_162 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_163)) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_164 = __f0.clone();
t_165 = v_12.f_0.clone();
t_166 = v_12.f_1.clone();
t_167 = v_12.f_2.clone();
t_168 = v_12.f_3.clone();
t_169 = v_12.f_4.clone();
t_170 = Tstd_Tuple5_e5fdf935 { f_0: t_165, f_1: t_166, f_2: t_167, f_3: t_168, f_4: t_169 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_170)) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_171 = __f0.clone();
t_172 = v_12.f_0.clone();
t_173 = v_12.f_1.clone();
t_174 = v_12.f_2.clone();
t_175 = v_12.f_3.clone();
t_176 = v_12.f_4.clone();
t_177 = Tstd_Tuple5_e5fdf935 { f_0: t_172, f_1: t_173, f_2: t_174, f_3: t_175, f_4: t_176 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_177)) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_178 = __f0.clone();
v_179 = __f1.clone();
t_180 = v_12.f_0.clone();
t_181 = v_12.f_1.clone();
t_182 = v_12.f_2.clone();
t_183 = v_12.f_3.clone();
t_184 = v_12.f_4.clone();
t_185 = Tstd_Tuple5_e5fdf935 { f_0: t_180, f_1: t_181, f_2: t_182, f_3: t_183, f_4: t_184 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_185)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_186 = __f0.clone();
v_187 = __f1.clone();
t_188 = v_12.f_0.clone();
t_189 = v_12.f_1.clone();
t_190 = v_12.f_2.clone();
t_191 = v_12.f_3.clone();
t_192 = v_12.f_4.clone();
t_193 = Tstd_Tuple5_e5fdf935 { f_0: t_188, f_1: t_189, f_2: t_190, f_3: t_191, f_4: t_192 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_193)) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_194 = __f0.clone();
x_195 = v_194.f_0.clone();
t_196 = v_194.f_2.clone();
x_197 = t_196.f_0.clone();
t_198 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_199 = v_12.f_3.clone();
t_200 = k_std_map_get_2cc4e412_u(t_198, t_199, x_195.clone());
{ let __nm_s = t_200;
match &*__nm_s.v {
__nm_Tstd_Option_8996bc76::C0 => {
t_201 = a0.f_5.clone();
t_202 = k_strata_kernel_settings_definition_4873b07d_u(t_201, x_195.clone());
{ let __nm_s = t_202;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
r_206 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_203 = __f0.clone();
t_204 = v_203.f_2.clone();
t_205 = t_204.f_0.clone();
r_206 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_205)) };
}
_ => {
__nm_trap();
}
}
}
r_208 = r_206;
}
__nm_Tstd_Option_8996bc76::C1(__f0) => {
v_207 = __f0.clone();
r_208 = v_207;
}
_ => {
__nm_trap();
}
}
}
x_209 = r_208;
t_210 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_211 = v_12.f_4.clone();
t_212 = k_std_set_has_518234f8_u(t_210, t_211, x_195.clone());
t_213 = ((t_212) ^ (1u8));
t_214 = Big::S(0i64);
t_215 = k_strata_kernel_settings_overrides_of_40b54414_u(a0.clone(), x_195.clone());
t_216 = __nm_bofu((((t_215.len() as u64)) as u128));
t_217 = __nm_blt(t_214, t_216);
t_218 = ((t_213) & (t_217));
if (t_218) != 0 {
{ let __nm_s = x_209;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_230 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_219 = __f0.clone();
t_220 = __nm_seq(&*(v_219.clone()), &*(x_197.clone()));
t_221 = ((t_220) ^ (1u8));
if (t_221) != 0 {
t_222 = x_195.f_0.clone();
t_223 = __nm_cat(&*(x_197.clone()), &*(Arc::<str>::from(" while overrides of it exist (SET-004)")));
t_224 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_223));
t_225 = __nm_cat(&*(v_219), &*(t_224));
t_226 = __nm_cat(&*(Arc::<str>::from(": the type changes from ")), &*(t_225));
t_227 = __nm_cat(&*(t_222), &*(t_226));
t_228 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_227));
r_229 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_228)) };
} else {
r_229 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_230 = r_229;
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
} else {
r_231 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
x_232 = r_231;
{ let __nm_s = x_232;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_233 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_234 = v_12.f_2.clone();
t_235 = k_std_map_get_9c42037d_u(t_233, t_234, x_195.clone());
{ let __nm_s = t_235;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_237 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0.clone(), x_195.clone());
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_236 = __f0.clone();
r_237 = v_236;
}
_ => {
__nm_trap();
}
}
}
x_238 = (r_237).wrapping_add(1u64);
t_239 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_240 = v_12.f_2.clone();
x_241 = k_std_map_insert_29616172_u(t_239, t_240, x_195.clone(), x_238);
t_242 = v_12.f_1.clone();
t_243 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_244 = a0.f_0.clone();
t_245 = t_244.f_0.clone();
t_246 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(x_195.clone(), t_243, t_245)) };
x_247 = { let mut __t = t_242; let __v = t_246; __nm_push("strata.kernel.settings.schema_change_effects", &mut __t, __v); __t };
t_248 = v_12.f_0.clone();
t_249 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_250 = v_12.f_3.clone();
t_251 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_197)) };
t_252 = k_std_map_insert_7ede08ac_u(t_249, t_250, x_195, t_251);
t_253 = v_12.f_4.clone();
t_254 = Tstd_Tuple5_e5fdf935 { f_0: t_248, f_1: x_247, f_2: x_241, f_3: t_252, f_4: t_253 };
r_256 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_254)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_255 = __f0.clone();
r_256 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C1(v_255)) };
}
_ => {
__nm_trap();
}
}
}
r_568 = r_256;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_257 = __f0.clone();
t_258 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_259 = v_12.f_2.clone();
t_260 = k_std_map_get_9c42037d_u(t_258, t_259, v_257.clone());
{ let __nm_s = t_260;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_262 = k_strata_kernel_settings_tenant_revision_e2978f36_u(a0.clone(), v_257.clone());
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_261 = __f0.clone();
r_262 = v_261;
}
_ => {
__nm_trap();
}
}
}
x_263 = (r_262).wrapping_add(1u64);
t_264 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_265 = v_12.f_2.clone();
x_266 = k_std_map_insert_29616172_u(t_264, t_265, v_257.clone(), x_263);
t_267 = v_12.f_1.clone();
t_268 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_269 = a0.f_0.clone();
t_270 = t_269.f_0.clone();
t_271 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C7(v_257.clone(), t_268, t_270)) };
x_272 = { let mut __t = t_267; let __v = t_271; __nm_push("strata.kernel.settings.schema_change_effects", &mut __t, __v); __t };
t_273 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_274 = v_12.f_4.clone();
t_275 = k_std_set_has_518234f8_u(t_273, t_274, v_257.clone());
if (t_275) != 0 {
r_287 = v_12.f_0.clone();
} else {
t_276 = k_strata_kernel_settings_overrides_of_40b54414_u(a0.clone(), v_257.clone());
t_277 = v_12.f_0.clone();
t_278 = t_277;
t_280 = 0u64;
t_281 = (t_276.len() as u64);
'l_L_282: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
if ((((t_280) >= (t_281)) as u8)) != 0 {
break 'l_L_282;
} else {
}
t_279 = t_276[__nm_ix(t_280)].clone();
t_283 = t_279.f_0.clone();
t_284 = t_279.f_1.clone();
t_285 = t_279.f_2.clone();
t_286 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C6(t_283, t_284, t_285)) };
{ let __v = t_286; __nm_push("strata.kernel.settings.schema_change_effects", &mut t_278, __v); }
t_280 = (t_280).wrapping_add(1u64);
}
r_287 = t_278;
}
t_288 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_289 = v_12.f_3.clone();
t_290 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_291 = k_std_map_insert_7ede08ac_u(t_288, t_289, v_257.clone(), t_290);
t_292 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_293 = v_12.f_4.clone();
t_294 = k_std_set_has_518234f8_u(t_292, t_293, v_257.clone());
if (t_294) != 0 {
r_297 = v_12.f_4.clone();
} else {
t_295 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_296 = v_12.f_4.clone();
r_297 = k_std_set_insert_b2ba1b2d_u(t_295, t_296, v_257);
}
t_298 = Tstd_Tuple5_e5fdf935 { f_0: r_287, f_1: x_272, f_2: x_266, f_3: t_291, f_4: r_297 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_298)) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_299 = __f0.clone();
t_300 = v_12.f_0.clone();
t_301 = v_12.f_1.clone();
t_302 = v_12.f_2.clone();
t_303 = v_12.f_3.clone();
t_304 = v_12.f_4.clone();
t_305 = Tstd_Tuple5_e5fdf935 { f_0: t_300, f_1: t_301, f_2: t_302, f_3: t_303, f_4: t_304 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_305)) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_306 = __f0.clone();
t_307 = v_12.f_0.clone();
t_308 = v_12.f_1.clone();
t_309 = v_12.f_2.clone();
t_310 = v_12.f_3.clone();
t_311 = v_12.f_4.clone();
t_312 = Tstd_Tuple5_e5fdf935 { f_0: t_307, f_1: t_308, f_2: t_309, f_3: t_310, f_4: t_311 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_312)) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_313 = __f0.clone();
t_314 = v_12.f_0.clone();
t_315 = v_12.f_1.clone();
t_316 = v_12.f_2.clone();
t_317 = v_12.f_3.clone();
t_318 = v_12.f_4.clone();
t_319 = Tstd_Tuple5_e5fdf935 { f_0: t_314, f_1: t_315, f_2: t_316, f_3: t_317, f_4: t_318 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_319)) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_320 = __f0.clone();
t_321 = v_12.f_0.clone();
t_322 = v_12.f_1.clone();
t_323 = v_12.f_2.clone();
t_324 = v_12.f_3.clone();
t_325 = v_12.f_4.clone();
t_326 = Tstd_Tuple5_e5fdf935 { f_0: t_321, f_1: t_322, f_2: t_323, f_3: t_324, f_4: t_325 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_326)) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_327 = __f0.clone();
t_328 = v_12.f_0.clone();
t_329 = v_12.f_1.clone();
t_330 = v_12.f_2.clone();
t_331 = v_12.f_3.clone();
t_332 = v_12.f_4.clone();
t_333 = Tstd_Tuple5_e5fdf935 { f_0: t_328, f_1: t_329, f_2: t_330, f_3: t_331, f_4: t_332 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_333)) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_334 = __f0.clone();
t_335 = v_12.f_0.clone();
t_336 = v_12.f_1.clone();
t_337 = v_12.f_2.clone();
t_338 = v_12.f_3.clone();
t_339 = v_12.f_4.clone();
t_340 = Tstd_Tuple5_e5fdf935 { f_0: t_335, f_1: t_336, f_2: t_337, f_3: t_338, f_4: t_339 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_340)) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_341 = __f0.clone();
v_342 = __f1.clone();
t_343 = v_12.f_0.clone();
t_344 = v_12.f_1.clone();
t_345 = v_12.f_2.clone();
t_346 = v_12.f_3.clone();
t_347 = v_12.f_4.clone();
t_348 = Tstd_Tuple5_e5fdf935 { f_0: t_343, f_1: t_344, f_2: t_345, f_3: t_346, f_4: t_347 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_348)) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_349 = __f0.clone();
t_350 = v_12.f_0.clone();
t_351 = v_12.f_1.clone();
t_352 = v_12.f_2.clone();
t_353 = v_12.f_3.clone();
t_354 = v_12.f_4.clone();
t_355 = Tstd_Tuple5_e5fdf935 { f_0: t_350, f_1: t_351, f_2: t_352, f_3: t_353, f_4: t_354 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_355)) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_356 = __f0.clone();
v_357 = __f1.clone();
t_358 = v_12.f_0.clone();
t_359 = v_12.f_1.clone();
t_360 = v_12.f_2.clone();
t_361 = v_12.f_3.clone();
t_362 = v_12.f_4.clone();
t_363 = Tstd_Tuple5_e5fdf935 { f_0: t_358, f_1: t_359, f_2: t_360, f_3: t_361, f_4: t_362 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_363)) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_364 = __f0.clone();
t_365 = v_12.f_0.clone();
t_366 = v_12.f_1.clone();
t_367 = v_12.f_2.clone();
t_368 = v_12.f_3.clone();
t_369 = v_12.f_4.clone();
t_370 = Tstd_Tuple5_e5fdf935 { f_0: t_365, f_1: t_366, f_2: t_367, f_3: t_368, f_4: t_369 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_370)) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_371 = __f0.clone();
v_372 = __f1.clone();
t_373 = v_12.f_0.clone();
t_374 = v_12.f_1.clone();
t_375 = v_12.f_2.clone();
t_376 = v_12.f_3.clone();
t_377 = v_12.f_4.clone();
t_378 = Tstd_Tuple5_e5fdf935 { f_0: t_373, f_1: t_374, f_2: t_375, f_3: t_376, f_4: t_377 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_378)) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_379 = __f0.clone();
t_380 = v_12.f_0.clone();
t_381 = v_12.f_1.clone();
t_382 = v_12.f_2.clone();
t_383 = v_12.f_3.clone();
t_384 = v_12.f_4.clone();
t_385 = Tstd_Tuple5_e5fdf935 { f_0: t_380, f_1: t_381, f_2: t_382, f_3: t_383, f_4: t_384 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_385)) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_386 = __f0.clone();
v_387 = __f1.clone();
t_388 = v_12.f_0.clone();
t_389 = v_12.f_1.clone();
t_390 = v_12.f_2.clone();
t_391 = v_12.f_3.clone();
t_392 = v_12.f_4.clone();
t_393 = Tstd_Tuple5_e5fdf935 { f_0: t_388, f_1: t_389, f_2: t_390, f_3: t_391, f_4: t_392 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_393)) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_394 = __f0.clone();
t_395 = v_12.f_0.clone();
t_396 = v_12.f_1.clone();
t_397 = v_12.f_2.clone();
t_398 = v_12.f_3.clone();
t_399 = v_12.f_4.clone();
t_400 = Tstd_Tuple5_e5fdf935 { f_0: t_395, f_1: t_396, f_2: t_397, f_3: t_398, f_4: t_399 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_400)) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_401 = __f0.clone();
v_402 = __f1.clone();
t_403 = v_12.f_0.clone();
t_404 = v_12.f_1.clone();
t_405 = v_12.f_2.clone();
t_406 = v_12.f_3.clone();
t_407 = v_12.f_4.clone();
t_408 = Tstd_Tuple5_e5fdf935 { f_0: t_403, f_1: t_404, f_2: t_405, f_3: t_406, f_4: t_407 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_408)) };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_409 = __f0.clone();
t_410 = v_12.f_0.clone();
t_411 = v_12.f_1.clone();
t_412 = v_12.f_2.clone();
t_413 = v_12.f_3.clone();
t_414 = v_12.f_4.clone();
t_415 = Tstd_Tuple5_e5fdf935 { f_0: t_410, f_1: t_411, f_2: t_412, f_3: t_413, f_4: t_414 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_415)) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_416 = __f0.clone();
t_417 = v_12.f_0.clone();
t_418 = v_12.f_1.clone();
t_419 = v_12.f_2.clone();
t_420 = v_12.f_3.clone();
t_421 = v_12.f_4.clone();
t_422 = Tstd_Tuple5_e5fdf935 { f_0: t_417, f_1: t_418, f_2: t_419, f_3: t_420, f_4: t_421 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_422)) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_423 = __f0.clone();
t_424 = v_12.f_0.clone();
t_425 = v_12.f_1.clone();
t_426 = v_12.f_2.clone();
t_427 = v_12.f_3.clone();
t_428 = v_12.f_4.clone();
t_429 = Tstd_Tuple5_e5fdf935 { f_0: t_424, f_1: t_425, f_2: t_426, f_3: t_427, f_4: t_428 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_429)) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_430 = __f0.clone();
t_431 = v_12.f_0.clone();
t_432 = v_12.f_1.clone();
t_433 = v_12.f_2.clone();
t_434 = v_12.f_3.clone();
t_435 = v_12.f_4.clone();
t_436 = Tstd_Tuple5_e5fdf935 { f_0: t_431, f_1: t_432, f_2: t_433, f_3: t_434, f_4: t_435 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_436)) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_437 = __f0.clone();
t_438 = v_12.f_0.clone();
t_439 = v_12.f_1.clone();
t_440 = v_12.f_2.clone();
t_441 = v_12.f_3.clone();
t_442 = v_12.f_4.clone();
t_443 = Tstd_Tuple5_e5fdf935 { f_0: t_438, f_1: t_439, f_2: t_440, f_3: t_441, f_4: t_442 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_443)) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_444 = __f0.clone();
t_445 = v_12.f_0.clone();
t_446 = v_12.f_1.clone();
t_447 = v_12.f_2.clone();
t_448 = v_12.f_3.clone();
t_449 = v_12.f_4.clone();
t_450 = Tstd_Tuple5_e5fdf935 { f_0: t_445, f_1: t_446, f_2: t_447, f_3: t_448, f_4: t_449 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_450)) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_451 = __f0.clone();
t_452 = v_12.f_0.clone();
t_453 = v_12.f_1.clone();
t_454 = v_12.f_2.clone();
t_455 = v_12.f_3.clone();
t_456 = v_12.f_4.clone();
t_457 = Tstd_Tuple5_e5fdf935 { f_0: t_452, f_1: t_453, f_2: t_454, f_3: t_455, f_4: t_456 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_457)) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_458 = __f0.clone();
t_459 = v_12.f_0.clone();
t_460 = v_12.f_1.clone();
t_461 = v_12.f_2.clone();
t_462 = v_12.f_3.clone();
t_463 = v_12.f_4.clone();
t_464 = Tstd_Tuple5_e5fdf935 { f_0: t_459, f_1: t_460, f_2: t_461, f_3: t_462, f_4: t_463 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_464)) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_465 = __f0.clone();
t_466 = v_12.f_0.clone();
t_467 = v_12.f_1.clone();
t_468 = v_12.f_2.clone();
t_469 = v_12.f_3.clone();
t_470 = v_12.f_4.clone();
t_471 = Tstd_Tuple5_e5fdf935 { f_0: t_466, f_1: t_467, f_2: t_468, f_3: t_469, f_4: t_470 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_471)) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_472 = __f0.clone();
v_473 = __f1.clone();
t_474 = v_12.f_0.clone();
t_475 = v_12.f_1.clone();
t_476 = v_12.f_2.clone();
t_477 = v_12.f_3.clone();
t_478 = v_12.f_4.clone();
t_479 = Tstd_Tuple5_e5fdf935 { f_0: t_474, f_1: t_475, f_2: t_476, f_3: t_477, f_4: t_478 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_479)) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_480 = __f0.clone();
t_481 = v_12.f_0.clone();
t_482 = v_12.f_1.clone();
t_483 = v_12.f_2.clone();
t_484 = v_12.f_3.clone();
t_485 = v_12.f_4.clone();
t_486 = Tstd_Tuple5_e5fdf935 { f_0: t_481, f_1: t_482, f_2: t_483, f_3: t_484, f_4: t_485 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_486)) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_487 = __f0.clone();
t_488 = v_12.f_0.clone();
t_489 = v_12.f_1.clone();
t_490 = v_12.f_2.clone();
t_491 = v_12.f_3.clone();
t_492 = v_12.f_4.clone();
t_493 = Tstd_Tuple5_e5fdf935 { f_0: t_488, f_1: t_489, f_2: t_490, f_3: t_491, f_4: t_492 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_493)) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_494 = __f0.clone();
v_495 = __f1.clone();
v_496 = __f2.clone();
t_497 = v_12.f_0.clone();
t_498 = v_12.f_1.clone();
t_499 = v_12.f_2.clone();
t_500 = v_12.f_3.clone();
t_501 = v_12.f_4.clone();
t_502 = Tstd_Tuple5_e5fdf935 { f_0: t_497, f_1: t_498, f_2: t_499, f_3: t_500, f_4: t_501 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_502)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_503 = __f0.clone();
v_504 = __f1.clone();
v_505 = __f2.clone();
v_506 = __f3.clone();
t_507 = v_12.f_0.clone();
t_508 = v_12.f_1.clone();
t_509 = v_12.f_2.clone();
t_510 = v_12.f_3.clone();
t_511 = v_12.f_4.clone();
t_512 = Tstd_Tuple5_e5fdf935 { f_0: t_507, f_1: t_508, f_2: t_509, f_3: t_510, f_4: t_511 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_512)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_513 = __f0.clone();
v_514 = __f1.clone();
v_515 = __f2.clone();
v_516 = __f3.clone();
v_517 = __f4.clone();
v_518 = __f5.clone();
t_519 = v_12.f_0.clone();
t_520 = v_12.f_1.clone();
t_521 = v_12.f_2.clone();
t_522 = v_12.f_3.clone();
t_523 = v_12.f_4.clone();
t_524 = Tstd_Tuple5_e5fdf935 { f_0: t_519, f_1: t_520, f_2: t_521, f_3: t_522, f_4: t_523 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_524)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_525 = __f0.clone();
v_526 = __f1.clone();
t_527 = v_12.f_0.clone();
t_528 = v_12.f_1.clone();
t_529 = v_12.f_2.clone();
t_530 = v_12.f_3.clone();
t_531 = v_12.f_4.clone();
t_532 = Tstd_Tuple5_e5fdf935 { f_0: t_527, f_1: t_528, f_2: t_529, f_3: t_530, f_4: t_531 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_532)) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_533 = __f0.clone();
t_534 = v_12.f_0.clone();
t_535 = v_12.f_1.clone();
t_536 = v_12.f_2.clone();
t_537 = v_12.f_3.clone();
t_538 = v_12.f_4.clone();
t_539 = Tstd_Tuple5_e5fdf935 { f_0: t_534, f_1: t_535, f_2: t_536, f_3: t_537, f_4: t_538 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_539)) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_540 = __f0.clone();
t_541 = v_12.f_0.clone();
t_542 = v_12.f_1.clone();
t_543 = v_12.f_2.clone();
t_544 = v_12.f_3.clone();
t_545 = v_12.f_4.clone();
t_546 = Tstd_Tuple5_e5fdf935 { f_0: t_541, f_1: t_542, f_2: t_543, f_3: t_544, f_4: t_545 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_546)) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_547 = __f0.clone();
t_548 = v_12.f_0.clone();
t_549 = v_12.f_1.clone();
t_550 = v_12.f_2.clone();
t_551 = v_12.f_3.clone();
t_552 = v_12.f_4.clone();
t_553 = Tstd_Tuple5_e5fdf935 { f_0: t_548, f_1: t_549, f_2: t_550, f_3: t_551, f_4: t_552 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_553)) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_554 = __f0.clone();
t_555 = v_12.f_0.clone();
t_556 = v_12.f_1.clone();
t_557 = v_12.f_2.clone();
t_558 = v_12.f_3.clone();
t_559 = v_12.f_4.clone();
t_560 = Tstd_Tuple5_e5fdf935 { f_0: t_555, f_1: t_556, f_2: t_557, f_3: t_558, f_4: t_559 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_560)) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_561 = __f0.clone();
t_562 = v_12.f_0.clone();
t_563 = v_12.f_1.clone();
t_564 = v_12.f_2.clone();
t_565 = v_12.f_3.clone();
t_566 = v_12.f_4.clone();
t_567 = Tstd_Tuple5_e5fdf935 { f_0: t_562, f_1: t_563, f_2: t_564, f_3: t_565, f_4: t_566 };
r_568 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C0(t_567)) };
}
_ => {
__nm_trap();
}
}
}
r_570 = r_568;
}
__nm_Tstrata_types_Result_fc0e846d::C1(__f0) => {
v_569 = __f0.clone();
r_570 = Tstrata_types_Result_fc0e846d { v: Arc::new(__nm_Tstrata_types_Result_fc0e846d::C1(v_569)) };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_570;
t_9 = (t_9).wrapping_add(1u64);
}
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fc0e846d::C0(__f0) => {
v_571 = __f0.clone();
t_572 = v_571.f_2.clone();
t_573 = k_std_map_entries_25629316(t_572);
t_574 = v_571.f_0.clone();
t_575 = t_574;
t_577 = 0u64;
t_578 = (t_573.len() as u64);
'l_L_579: loop {
__nm_tick("strata.kernel.settings.schema_change_effects");
if ((((t_577) >= (t_578)) as u8)) != 0 {
break 'l_L_579;
} else {
}
t_576 = t_573[__nm_ix(t_577)].clone();
t_580 = t_576.f_0.clone();
t_581 = t_576.f_1.clone();
t_582 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C7(t_580, t_581)) };
{ let __v = t_582; __nm_push("strata.kernel.settings.schema_change_effects", &mut t_575, __v); }
t_577 = (t_577).wrapping_add(1u64);
}
t_583 = v_571.f_1.clone();
t_584 = Tstrata_kernel_settings_SchemaEffects { f_0: t_575, f_1: t_583 };
r_586 = Tstrata_types_Result_7e8a13cb { v: Arc::new(__nm_Tstrata_types_Result_7e8a13cb::C0(t_584)) };
}
__nm_Tstrata_types_Result_fc0e846d::C1(__f0) => {
v_585 = __f0.clone();
r_586 = Tstrata_types_Result_7e8a13cb { v: Arc::new(__nm_Tstrata_types_Result_7e8a13cb::C1(v_585)) };
}
_ => {
__nm_trap();
}
}
}
return r_586;
}

pub fn k_strata_kernel_settings_tenant_revision_e2978f36_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_SettingId) -> u64 {
let mut t_0: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_1: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_e27ac76d = Tstd_Map_e27ac76d::__nm_zero();
let mut t_4: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_5: u64 = 0u64;
let mut r_6: u64 = 0u64;
let mut r_7: u64 = 0u64;
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_7 = 0u64;
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_3 = v_1.f_1.clone();
t_4 = k_std_map_get_9c42037d_u(t_2, t_3, a1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_6 = 0u64;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_templates_is_name_127d28c7(mut a0: Arc<str>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut t_16: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
t_0 = Big::S(64i64);
t_1 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_19 = 0u8;
} else {
t_3 = k_std_str_char_len_96e96389(a0.clone());
t_4 = Big::S(1i64);
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
r_18 = 0u8;
} else {
t_6 = Big::S(0i64);
t_7 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_6);
t_8 = k_std_char_is_ascii_lower_bf9a6c9e(t_7);
if (t_8) != 0 {
t_16 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_templates_is_name_127d28c7_l_9(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_17 = k_std_str_all_chars_2cab6ee1_u(a0, t_16);
} else {
r_17 = 0u8;
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_kernel_templates_is_name_127d28c7_l_9(mut a0: u32) -> u8 {
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_10 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_10) != 0 {
r_15 = 1u8;
} else {
t_11 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_11) != 0 {
r_14 = 1u8;
} else {
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
r_14 = __nm_beq(t_12, t_13);
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_templates_line_problem_416253c7(mut a0: Arc<str>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_7: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_std_str_trim_f3b21b62(a0.clone());
t_1 = __nm_bofu(((__nm_sblen(&*(t_0))) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("is empty"))) };
} else {
t_7 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_templates_line_problem_416253c7_l_4(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_8 = k_std_str_any_chars_0109a723_u(a0.clone(), t_7);
if (t_8) != 0 {
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("has a line break"))) };
} else {
t_9 = Big::S(998i64);
t_10 = __nm_bofu(((__nm_sblen(&*(a0))) as u128));
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("is longer than 998 bytes"))) };
} else {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_13 = r_12;
}
r_14 = r_13;
}
return r_14;
}

pub fn k_strata_kernel_templates_line_problem_416253c7_l_4(mut a0: u32) -> u8 {
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
t_5 = (((a0) == (13u32)) as u8);
t_6 = (((a0) == (10u32)) as u8);
return ((t_5) | (t_6));
}

pub fn k_strata_kernel_templates_problems_ca8fa7cd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_1: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_4: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut r_5: Arc<Vec<Tstd_Tuple2_f132b38e>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_7: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut r_8: Arc<Vec<Tstd_Tuple2_07461b06>> = Arc::new(Vec::new());
let mut t_9: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_10: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut r_11: Arc<Vec<Tstd_Tuple2_e0dbabe7>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Tstd_Tuple2_e0dbabe7 = Tstd_Tuple2_e0dbabe7::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_18: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_19: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_22: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut x_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_26: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut r_29: u8 = 0u8;
let mut t_30: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Tstd_Tuple2_07461b06 = Tstd_Tuple2_07461b06::__nm_zero();
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_40: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_41: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_42: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut t_45: Tstrata_types_StructuredBlocks = Tstrata_types_StructuredBlocks::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Tstd_Tuple2_f132b38e = Tstd_Tuple2_f132b38e::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut t_52: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_53: Big = Big::default();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut r_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut r_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: u8 = 0u8;
let mut t_91: u8 = 0u8;
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut r_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut r_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut r_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Big = Big::default();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: u8 = 0u8;
let mut t_138: u8 = 0u8;
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut r_144: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: u8 = 0u8;
let mut t_151: u8 = 0u8;
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut r_157: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_158: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: u8 = 0u8;
let mut t_162: u8 = 0u8;
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: u8 = 0u8;
let mut t_166: u8 = 0u8;
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut r_172: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: u8 = 0u8;
let mut t_179: u8 = 0u8;
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Arc<str> = Arc::<str>::from("");
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut r_185: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_186: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut r_191: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_192: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_193: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_194: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_195: u64 = 0u64;
let mut t_196: u64 = 0u64;
let mut t_198: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_199: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_200: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_201: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_202: u64 = 0u64;
let mut t_203: u64 = 0u64;
let mut t_205: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_206: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_208: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_210: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_211: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_212: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_213: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_214: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_215: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_217: Arc<str> = Arc::<str>::from("");
let mut v_218: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_219: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_220: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_221: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_222: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_223: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_224: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_225: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_226: u8 = 0u8;
let mut t_227: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_228: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_229: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_230: u8 = 0u8;
let mut t_231: u8 = 0u8;
let mut t_232: u8 = 0u8;
let mut t_233: u8 = 0u8;
let mut t_234: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: u8 = 0u8;
let mut t_246: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_247: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_248: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_249: u8 = 0u8;
let mut t_250: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_251: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_252: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_253: u8 = 0u8;
let mut t_254: u8 = 0u8;
let mut t_255: u8 = 0u8;
let mut t_256: u8 = 0u8;
let mut t_257: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_258: Arc<str> = Arc::<str>::from("");
let mut t_259: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut r_267: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_268: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_269: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_270: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_271: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_272: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_273: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_274: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_275: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_276: u8 = 0u8;
let mut t_277: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_278: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_279: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_280: u8 = 0u8;
let mut t_281: u8 = 0u8;
let mut t_282: u8 = 0u8;
let mut t_283: u8 = 0u8;
let mut t_284: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: u8 = 0u8;
let mut t_296: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_297: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_298: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_299: u8 = 0u8;
let mut t_300: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_301: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_302: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_303: u8 = 0u8;
let mut t_304: u8 = 0u8;
let mut t_305: u8 = 0u8;
let mut t_306: u8 = 0u8;
let mut t_307: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut r_317: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_318: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_319: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_320: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_321: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_322: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_323: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_324: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_325: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_326: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_327: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_328: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_329: u8 = 0u8;
let mut t_330: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_331: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_332: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_333: u8 = 0u8;
let mut t_334: u8 = 0u8;
let mut t_335: u8 = 0u8;
let mut t_336: u8 = 0u8;
let mut t_337: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Arc<str> = Arc::<str>::from("");
let mut t_343: Arc<str> = Arc::<str>::from("");
let mut t_344: Arc<str> = Arc::<str>::from("");
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Arc<str> = Arc::<str>::from("");
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut t_348: u8 = 0u8;
let mut t_349: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_350: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_351: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_352: u8 = 0u8;
let mut t_353: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_354: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_355: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_356: u8 = 0u8;
let mut t_357: u8 = 0u8;
let mut t_358: u8 = 0u8;
let mut t_359: u8 = 0u8;
let mut t_360: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_361: Arc<str> = Arc::<str>::from("");
let mut t_362: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Arc<str> = Arc::<str>::from("");
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Arc<str> = Arc::<str>::from("");
let mut t_369: Arc<str> = Arc::<str>::from("");
let mut r_370: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_371: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_372: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_373: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_374: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_375: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_376: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_377: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_378: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_379: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_380: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_381: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_382: u32 = 0u32;
let mut v_383: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_384: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_385: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_386: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_387: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_388: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_389: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_390: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_11.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_AutomationDef>::new());
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_e7ba4442(v_1);
}
_ => {
__nm_trap();
}
}
}
t_3 = a0.f_18.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_5 = Arc::new(Vec::<Tstd_Tuple2_f132b38e>::new());
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_4 = __f0.clone();
r_5 = k_std_map_entries_b3d51411(v_4);
}
_ => {
__nm_trap();
}
}
}
t_6 = a0.f_17.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_8 = Arc::new(Vec::<Tstd_Tuple2_07461b06>::new());
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_7 = __f0.clone();
r_8 = k_std_map_entries_c50de35e(v_7);
}
_ => {
__nm_trap();
}
}
}
t_9 = a0.f_16.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_11 = Arc::new(Vec::<Tstd_Tuple2_e0dbabe7>::new());
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_10 = __f0.clone();
r_11 = k_std_map_entries_7e9dbede(v_10);
}
_ => {
__nm_trap();
}
}
}
t_12 = a1;
t_14 = 0u64;
t_15 = (r_11.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = r_11[__nm_ix(t_14)].clone();
t_17 = t_13.f_1.clone();
t_18 = t_13.f_0.clone();
t_19 = t_17.f_0.clone();
t_20 = t_17.f_1.clone();
t_21 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("subject"), f_1: t_20 };
t_22 = t_17.f_2.clone();
t_23 = t_22.f_0.clone();
x_24 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), Arc::<str>::from("mail"), t_18, t_19, t_21, t_23, t_12);
t_25 = a0.f_17.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_26 = __f0.clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_28 = t_13.f_0.clone();
r_29 = k_std_map_has_ed48918e_u(t_27, v_26, t_28);
}
_ => {
__nm_trap();
}
}
}
if (r_29) != 0 {
t_30 = t_13.f_0.clone();
t_31 = t_30.f_0.clone();
t_32 = __nm_cat(&*(t_31), &*(Arc::<str>::from(": is both a mail template and a notice template")));
t_33 = __nm_cat(&*(Arc::<str>::from("template ")), &*(t_32));
r_34 = { let mut __t = x_24; let __v = t_33; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_34 = x_24;
}
t_12 = r_34;
t_14 = (t_14).wrapping_add(1u64);
}
t_35 = t_12;
t_37 = 0u64;
t_38 = (r_8.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = r_8[__nm_ix(t_37)].clone();
t_40 = t_36.f_1.clone();
t_41 = t_36.f_0.clone();
t_42 = t_40.f_0.clone();
t_43 = t_40.f_1.clone();
t_44 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from("title"), f_1: t_43 };
t_45 = t_40.f_2.clone();
t_46 = t_45.f_0.clone();
t_35 = k_strata_kernel_templates_template_problem_e0a49b13_u(a0.clone(), Arc::<str>::from("notice"), t_41, t_42, t_44, t_46, t_35);
t_37 = (t_37).wrapping_add(1u64);
}
t_47 = t_35;
t_49 = 0u64;
t_50 = (r_5.len() as u64);
'l_L_51: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = r_5[__nm_ix(t_49)].clone();
t_52 = t_48.f_1.clone();
t_53 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_54 = t_52.f_2.clone();
t_55 = __nm_bofu(((__nm_sblen(&*(t_54))) as u128));
t_56 = __nm_blt(t_53, t_55);
if (t_56) != 0 {
t_57 = t_52.f_1.clone();
t_58 = t_57.f_0.clone();
t_59 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_58);
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_60 = __f0.clone();
t_61 = t_52.f_0.clone();
t_62 = k_strata_kernel_templates_is_name_127d28c7(t_61);
t_63 = ((t_62) ^ (1u8));
if (t_63) != 0 {
t_64 = t_48.f_0.clone();
t_65 = t_52.f_0.clone();
t_66 = __nm_seq(&*(t_64), &*(t_65));
t_67 = ((t_66) ^ (1u8));
if (t_67) != 0 {
t_68 = t_48.f_0.clone();
t_69 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_68));
t_70 = t_52.f_0.clone();
t_71 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_70));
t_72 = __nm_cat(&*(t_69), &*(t_71));
r_73 = { let mut __t = t_47; let __v = t_72; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_73 = t_47;
}
t_74 = t_48.f_0.clone();
t_75 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_74));
t_76 = __nm_cat(&*(t_75), &*(Arc::<str>::from(": the name is lower-case letters, digits and underscores, beginning with a letter")));
r_87 = { let mut __t = r_73; let __v = t_76; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_77 = t_48.f_0.clone();
t_78 = t_52.f_0.clone();
t_79 = __nm_seq(&*(t_77), &*(t_78));
t_80 = ((t_79) ^ (1u8));
if (t_80) != 0 {
t_81 = t_48.f_0.clone();
t_82 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_81));
t_83 = t_52.f_0.clone();
t_84 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_83));
t_85 = __nm_cat(&*(t_82), &*(t_84));
r_86 = { let mut __t = t_47; let __v = t_85; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_86 = t_47;
}
r_87 = r_86;
}
r_120 = r_87;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_88 = __f0.clone();
t_89 = t_52.f_0.clone();
t_90 = k_strata_kernel_templates_is_name_127d28c7(t_89);
t_91 = ((t_90) ^ (1u8));
if (t_91) != 0 {
t_92 = t_48.f_0.clone();
t_93 = t_52.f_0.clone();
t_94 = __nm_seq(&*(t_92), &*(t_93));
t_95 = ((t_94) ^ (1u8));
if (t_95) != 0 {
t_96 = t_48.f_0.clone();
t_97 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_96));
t_98 = t_52.f_0.clone();
t_99 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_98));
t_100 = __nm_cat(&*(t_97), &*(t_99));
r_101 = { let mut __t = t_47; let __v = t_100; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_101 = t_47;
}
t_102 = t_48.f_0.clone();
t_103 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_102));
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(": the name is lower-case letters, digits and underscores, beginning with a letter")));
r_115 = { let mut __t = r_101; let __v = t_104; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_105 = t_48.f_0.clone();
t_106 = t_52.f_0.clone();
t_107 = __nm_seq(&*(t_105), &*(t_106));
t_108 = ((t_107) ^ (1u8));
if (t_108) != 0 {
t_109 = t_48.f_0.clone();
t_110 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_109));
t_111 = t_52.f_0.clone();
t_112 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_111));
t_113 = __nm_cat(&*(t_110), &*(t_112));
r_114 = { let mut __t = t_47; let __v = t_113; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_114 = t_47;
}
r_115 = r_114;
}
t_116 = t_48.f_0.clone();
t_117 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_116));
t_118 = __nm_cat(&*(Arc::<str>::from(": expression: ")), &*(v_88));
t_119 = __nm_cat(&*(t_117), &*(t_118));
r_120 = { let mut __t = r_115; let __v = t_119; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_121 = t_48.f_0.clone();
t_122 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_121));
t_123 = k_strata_kernel_limits_MAX_STRING_BYTES_79b96688(0u8);
t_124 = __nm_bdec(t_123);
t_125 = __nm_cat(&*(t_124), &*(Arc::<str>::from(" bytes")));
t_126 = __nm_cat(&*(Arc::<str>::from(": the fallback is longer than ")), &*(t_125));
t_127 = __nm_cat(&*(t_122), &*(t_126));
r_192 = { let mut __t = r_120; let __v = t_127; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_128 = t_52.f_1.clone();
t_129 = t_128.f_0.clone();
t_130 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_129);
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_131 = __f0.clone();
t_132 = t_52.f_0.clone();
t_133 = k_strata_kernel_templates_is_name_127d28c7(t_132);
t_134 = ((t_133) ^ (1u8));
if (t_134) != 0 {
t_135 = t_48.f_0.clone();
t_136 = t_52.f_0.clone();
t_137 = __nm_seq(&*(t_135), &*(t_136));
t_138 = ((t_137) ^ (1u8));
if (t_138) != 0 {
t_139 = t_48.f_0.clone();
t_140 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_139));
t_141 = t_52.f_0.clone();
t_142 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_141));
t_143 = __nm_cat(&*(t_140), &*(t_142));
r_144 = { let mut __t = t_47; let __v = t_143; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_144 = t_47;
}
t_145 = t_48.f_0.clone();
t_146 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_145));
t_147 = __nm_cat(&*(t_146), &*(Arc::<str>::from(": the name is lower-case letters, digits and underscores, beginning with a letter")));
r_158 = { let mut __t = r_144; let __v = t_147; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_148 = t_48.f_0.clone();
t_149 = t_52.f_0.clone();
t_150 = __nm_seq(&*(t_148), &*(t_149));
t_151 = ((t_150) ^ (1u8));
if (t_151) != 0 {
t_152 = t_48.f_0.clone();
t_153 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_152));
t_154 = t_52.f_0.clone();
t_155 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_154));
t_156 = __nm_cat(&*(t_153), &*(t_155));
r_157 = { let mut __t = t_47; let __v = t_156; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_157 = t_47;
}
r_158 = r_157;
}
r_191 = r_158;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_159 = __f0.clone();
t_160 = t_52.f_0.clone();
t_161 = k_strata_kernel_templates_is_name_127d28c7(t_160);
t_162 = ((t_161) ^ (1u8));
if (t_162) != 0 {
t_163 = t_48.f_0.clone();
t_164 = t_52.f_0.clone();
t_165 = __nm_seq(&*(t_163), &*(t_164));
t_166 = ((t_165) ^ (1u8));
if (t_166) != 0 {
t_167 = t_48.f_0.clone();
t_168 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_167));
t_169 = t_52.f_0.clone();
t_170 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_169));
t_171 = __nm_cat(&*(t_168), &*(t_170));
r_172 = { let mut __t = t_47; let __v = t_171; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_172 = t_47;
}
t_173 = t_48.f_0.clone();
t_174 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_173));
t_175 = __nm_cat(&*(t_174), &*(Arc::<str>::from(": the name is lower-case letters, digits and underscores, beginning with a letter")));
r_186 = { let mut __t = r_172; let __v = t_175; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_176 = t_48.f_0.clone();
t_177 = t_52.f_0.clone();
t_178 = __nm_seq(&*(t_176), &*(t_177));
t_179 = ((t_178) ^ (1u8));
if (t_179) != 0 {
t_180 = t_48.f_0.clone();
t_181 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_180));
t_182 = t_52.f_0.clone();
t_183 = __nm_cat(&*(Arc::<str>::from(": is stored under another name, ")), &*(t_182));
t_184 = __nm_cat(&*(t_181), &*(t_183));
r_185 = { let mut __t = t_47; let __v = t_184; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_185 = t_47;
}
r_186 = r_185;
}
t_187 = t_48.f_0.clone();
t_188 = __nm_cat(&*(Arc::<str>::from("token ")), &*(t_187));
t_189 = __nm_cat(&*(Arc::<str>::from(": expression: ")), &*(v_159));
t_190 = __nm_cat(&*(t_188), &*(t_189));
r_191 = { let mut __t = r_186; let __v = t_190; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_192 = r_191;
}
t_47 = r_192;
t_49 = (t_49).wrapping_add(1u64);
}
t_193 = t_47;
t_195 = 0u64;
t_196 = (r_2.len() as u64);
'l_L_197: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_195) >= (t_196)) as u8)) != 0 {
break 'l_L_197;
} else {
}
t_194 = r_2[__nm_ix(t_195)].clone();
t_198 = t_194.f_5.clone();
t_199 = k_std_map_entries_34121954(t_198);
t_200 = t_193;
t_202 = 0u64;
t_203 = (t_199.len() as u64);
'l_L_204: loop {
__nm_tick("strata.kernel.templates.problems");
if ((((t_202) >= (t_203)) as u8)) != 0 {
break 'l_L_204;
} else {
}
t_201 = t_199[__nm_ix(t_202)].clone();
t_205 = t_201.f_1.clone();
t_206 = t_205.f_0.clone();
{ let __nm_s = t_206;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_207 = __f0.clone();
v_208 = __f1.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_209 = __f0.clone();
v_210 = __f1.clone();
v_211 = __f2.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_212 = __f0.clone();
v_213 = __f1.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_214 = __f0.clone();
v_215 = __f1.clone();
v_216 = __f2.clone();
v_217 = __f3.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_218 = __f0.clone();
v_219 = __f1.clone();
v_220 = __f2.clone();
v_221 = __f3.clone();
v_222 = __f4.clone();
t_223 = a0.f_17.clone();
{ let __nm_s = t_223;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_226 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_224 = __f0.clone();
t_225 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_226 = k_std_map_has_ed48918e_u(t_225, v_224, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_227 = a0.f_16.clone();
{ let __nm_s = t_227;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_230 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_228 = __f0.clone();
t_229 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_230 = k_std_map_has_5bd37e71_u(t_229, v_228, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_231 = ((r_230) ^ (1u8));
t_232 = ((r_226) & (t_231));
t_233 = ((1u8) & (t_232));
if (t_233) != 0 {
t_234 = t_194.f_0.clone();
t_235 = t_234.f_0.clone();
t_236 = t_201.f_0.clone();
t_237 = t_236.f_0.clone();
t_238 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_237));
t_239 = __nm_cat(&*(t_235), &*(t_238));
t_240 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_239));
t_241 = v_218.f_0.clone();
t_242 = __nm_cat(&*(t_241), &*(Arc::<str>::from(" as mail")));
t_243 = __nm_cat(&*(Arc::<str>::from(": sends the notice template ")), &*(t_242));
t_244 = __nm_cat(&*(t_240), &*(t_243));
r_268 = { let mut __t = t_200; let __v = t_244; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_245 = ((1u8) ^ (1u8));
t_246 = a0.f_16.clone();
{ let __nm_s = t_246;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_249 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_247 = __f0.clone();
t_248 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_249 = k_std_map_has_5bd37e71_u(t_248, v_247, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_250 = a0.f_17.clone();
{ let __nm_s = t_250;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_253 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_251 = __f0.clone();
t_252 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_253 = k_std_map_has_ed48918e_u(t_252, v_251, v_218.clone());
}
_ => {
__nm_trap();
}
}
}
t_254 = ((r_253) ^ (1u8));
t_255 = ((r_249) & (t_254));
t_256 = ((t_245) & (t_255));
if (t_256) != 0 {
t_257 = t_194.f_0.clone();
t_258 = t_257.f_0.clone();
t_259 = t_201.f_0.clone();
t_260 = t_259.f_0.clone();
t_261 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_260));
t_262 = __nm_cat(&*(t_258), &*(t_261));
t_263 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_262));
t_264 = v_218.f_0.clone();
t_265 = __nm_cat(&*(Arc::<str>::from(": creates a notice from the mail template ")), &*(t_264));
t_266 = __nm_cat(&*(t_263), &*(t_265));
r_267 = { let mut __t = t_200; let __v = t_266; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_267 = t_200;
}
r_268 = r_267;
}
r_390 = r_268;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_269 = __f0.clone();
v_270 = __f1.clone();
v_271 = __f2.clone();
v_272 = __f3.clone();
t_273 = a0.f_17.clone();
{ let __nm_s = t_273;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_276 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_274 = __f0.clone();
t_275 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_276 = k_std_map_has_ed48918e_u(t_275, v_274, v_269.clone());
}
_ => {
__nm_trap();
}
}
}
t_277 = a0.f_16.clone();
{ let __nm_s = t_277;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_280 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_278 = __f0.clone();
t_279 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_280 = k_std_map_has_5bd37e71_u(t_279, v_278, v_269.clone());
}
_ => {
__nm_trap();
}
}
}
t_281 = ((r_280) ^ (1u8));
t_282 = ((r_276) & (t_281));
t_283 = ((0u8) & (t_282));
if (t_283) != 0 {
t_284 = t_194.f_0.clone();
t_285 = t_284.f_0.clone();
t_286 = t_201.f_0.clone();
t_287 = t_286.f_0.clone();
t_288 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_287));
t_289 = __nm_cat(&*(t_285), &*(t_288));
t_290 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_289));
t_291 = v_269.f_0.clone();
t_292 = __nm_cat(&*(t_291), &*(Arc::<str>::from(" as mail")));
t_293 = __nm_cat(&*(Arc::<str>::from(": sends the notice template ")), &*(t_292));
t_294 = __nm_cat(&*(t_290), &*(t_293));
r_318 = { let mut __t = t_200; let __v = t_294; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_295 = ((0u8) ^ (1u8));
t_296 = a0.f_16.clone();
{ let __nm_s = t_296;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_299 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_297 = __f0.clone();
t_298 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_299 = k_std_map_has_5bd37e71_u(t_298, v_297, v_269.clone());
}
_ => {
__nm_trap();
}
}
}
t_300 = a0.f_17.clone();
{ let __nm_s = t_300;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_303 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_301 = __f0.clone();
t_302 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_303 = k_std_map_has_ed48918e_u(t_302, v_301, v_269.clone());
}
_ => {
__nm_trap();
}
}
}
t_304 = ((r_303) ^ (1u8));
t_305 = ((r_299) & (t_304));
t_306 = ((t_295) & (t_305));
if (t_306) != 0 {
t_307 = t_194.f_0.clone();
t_308 = t_307.f_0.clone();
t_309 = t_201.f_0.clone();
t_310 = t_309.f_0.clone();
t_311 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_310));
t_312 = __nm_cat(&*(t_308), &*(t_311));
t_313 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_312));
t_314 = v_269.f_0.clone();
t_315 = __nm_cat(&*(Arc::<str>::from(": creates a notice from the mail template ")), &*(t_314));
t_316 = __nm_cat(&*(t_313), &*(t_315));
r_317 = { let mut __t = t_200; let __v = t_316; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_317 = t_200;
}
r_318 = r_317;
}
r_390 = r_318;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_319 = __f0.clone();
v_320 = __f1.clone();
v_321 = __f2.clone();
v_322 = __f3.clone();
v_323 = __f4.clone();
v_324 = __f5.clone();
v_325 = __f6.clone();
t_326 = a0.f_17.clone();
{ let __nm_s = t_326;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_329 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_327 = __f0.clone();
t_328 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_329 = k_std_map_has_ed48918e_u(t_328, v_327, v_320.clone());
}
_ => {
__nm_trap();
}
}
}
t_330 = a0.f_16.clone();
{ let __nm_s = t_330;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_333 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_331 = __f0.clone();
t_332 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_333 = k_std_map_has_5bd37e71_u(t_332, v_331, v_320.clone());
}
_ => {
__nm_trap();
}
}
}
t_334 = ((r_333) ^ (1u8));
t_335 = ((r_329) & (t_334));
t_336 = ((1u8) & (t_335));
if (t_336) != 0 {
t_337 = t_194.f_0.clone();
t_338 = t_337.f_0.clone();
t_339 = t_201.f_0.clone();
t_340 = t_339.f_0.clone();
t_341 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_340));
t_342 = __nm_cat(&*(t_338), &*(t_341));
t_343 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_342));
t_344 = v_320.f_0.clone();
t_345 = __nm_cat(&*(t_344), &*(Arc::<str>::from(" as mail")));
t_346 = __nm_cat(&*(Arc::<str>::from(": sends the notice template ")), &*(t_345));
t_347 = __nm_cat(&*(t_343), &*(t_346));
r_371 = { let mut __t = t_200; let __v = t_347; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
t_348 = ((1u8) ^ (1u8));
t_349 = a0.f_16.clone();
{ let __nm_s = t_349;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_352 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_350 = __f0.clone();
t_351 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_352 = k_std_map_has_5bd37e71_u(t_351, v_350, v_320.clone());
}
_ => {
__nm_trap();
}
}
}
t_353 = a0.f_17.clone();
{ let __nm_s = t_353;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_356 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_354 = __f0.clone();
t_355 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_356 = k_std_map_has_ed48918e_u(t_355, v_354, v_320.clone());
}
_ => {
__nm_trap();
}
}
}
t_357 = ((r_356) ^ (1u8));
t_358 = ((r_352) & (t_357));
t_359 = ((t_348) & (t_358));
if (t_359) != 0 {
t_360 = t_194.f_0.clone();
t_361 = t_360.f_0.clone();
t_362 = t_201.f_0.clone();
t_363 = t_362.f_0.clone();
t_364 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_363));
t_365 = __nm_cat(&*(t_361), &*(t_364));
t_366 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_365));
t_367 = v_320.f_0.clone();
t_368 = __nm_cat(&*(Arc::<str>::from(": creates a notice from the mail template ")), &*(t_367));
t_369 = __nm_cat(&*(t_366), &*(t_368));
r_370 = { let mut __t = t_200; let __v = t_369; __nm_push("strata.kernel.templates.problems", &mut __t, __v); __t };
} else {
r_370 = t_200;
}
r_371 = r_370;
}
r_390 = r_371;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_372 = __f0.clone();
v_373 = __f1.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_374 = __f0.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_375 = __f0.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_376 = __f0.clone();
v_377 = __f1.clone();
v_378 = __f2.clone();
v_379 = __f3.clone();
v_380 = __f4.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_381 = __f0.clone();
v_382 = __f1.clone();
v_383 = __f2.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_384 = __f0.clone();
v_385 = __f1.clone();
v_386 = __f2.clone();
v_387 = __f3.clone();
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_390 = t_200;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_388 = __f0.clone();
v_389 = __f1.clone();
r_390 = t_200;
}
_ => {
__nm_trap();
}
}
}
t_200 = r_390;
t_202 = (t_202).wrapping_add(1u64);
}
t_193 = t_200;
t_195 = (t_195).wrapping_add(1u64);
}
return t_193;
}

pub fn k_strata_kernel_templates_template_problem_e0a49b13_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_TemplateId, mut a3: Tstrata_types_TemplateId, mut a4: Tstd_Tuple2_c93ae201, mut a5: Arc<str>, mut a6: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut x_0: Tstrata_kernel_blocks_Analysis = Tstrata_kernel_blocks_Analysis::__nm_zero();
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut r_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut r_67: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut t_83: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut v_84: Tstd_Map_19a9c94d = Tstd_Map_19a9c94d::__nm_zero();
let mut t_85: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_86: u8 = 0u8;
let mut t_87: u8 = 0u8;
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut r_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_blocks_analyse_7967b7b1(a5);
t_1 = x_0.f_1.clone();
t_2 = k_std_set_elements_d9bfcab4(t_1);
t_3 = x_0.f_0.clone();
t_4 = a4.f_1.clone();
t_5 = k_strata_kernel_templates_line_problem_416253c7(t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_6 = a3.f_0.clone();
t_7 = k_strata_kernel_templates_is_name_127d28c7(t_6);
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
t_11 = a2.f_0.clone();
t_12 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_11));
t_13 = __nm_cat(&*(a1.clone()), &*(t_12));
t_14 = a3.f_0.clone();
t_15 = __nm_cat(&*(Arc::<str>::from(": is stored under another id, ")), &*(t_14));
t_16 = __nm_cat(&*(t_13), &*(t_15));
r_17 = { let mut __t = a6; let __v = t_16; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_17 = a6;
}
t_18 = a2.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_18));
t_20 = __nm_cat(&*(a1.clone()), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(": the id is lower-case letters, digits and underscores, beginning with a letter")));
r_31 = { let mut __t = r_17; let __v = t_21; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
t_22 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
t_24 = a2.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_24));
t_26 = __nm_cat(&*(a1.clone()), &*(t_25));
t_27 = a3.f_0.clone();
t_28 = __nm_cat(&*(Arc::<str>::from(": is stored under another id, ")), &*(t_27));
t_29 = __nm_cat(&*(t_26), &*(t_28));
r_30 = { let mut __t = a6; let __v = t_29; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_30 = a6;
}
r_31 = r_30;
}
r_67 = r_31;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_32 = __f0.clone();
t_33 = a3.f_0.clone();
t_34 = k_strata_kernel_templates_is_name_127d28c7(t_33);
t_35 = ((t_34) ^ (1u8));
if (t_35) != 0 {
t_36 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_37 = ((t_36) ^ (1u8));
if (t_37) != 0 {
t_38 = a2.f_0.clone();
t_39 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_38));
t_40 = __nm_cat(&*(a1.clone()), &*(t_39));
t_41 = a3.f_0.clone();
t_42 = __nm_cat(&*(Arc::<str>::from(": is stored under another id, ")), &*(t_41));
t_43 = __nm_cat(&*(t_40), &*(t_42));
r_44 = { let mut __t = a6; let __v = t_43; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_44 = a6;
}
t_45 = a2.f_0.clone();
t_46 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_45));
t_47 = __nm_cat(&*(a1.clone()), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(": the id is lower-case letters, digits and underscores, beginning with a letter")));
r_58 = { let mut __t = r_44; let __v = t_48; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
t_49 = k_strata_types_TemplateId_eq_670d6872_u(a2.clone(), a3.clone());
t_50 = ((t_49) ^ (1u8));
if (t_50) != 0 {
t_51 = a2.f_0.clone();
t_52 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_51));
t_53 = __nm_cat(&*(a1.clone()), &*(t_52));
t_54 = a3.f_0.clone();
t_55 = __nm_cat(&*(Arc::<str>::from(": is stored under another id, ")), &*(t_54));
t_56 = __nm_cat(&*(t_53), &*(t_55));
r_57 = { let mut __t = a6; let __v = t_56; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_57 = a6;
}
r_58 = r_57;
}
t_59 = a2.f_0.clone();
t_60 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_59));
t_61 = __nm_cat(&*(a1.clone()), &*(t_60));
t_62 = a4.f_0.clone();
t_63 = __nm_cat(&*(Arc::<str>::from(" ")), &*(v_32));
t_64 = __nm_cat(&*(t_62), &*(t_63));
t_65 = __nm_cat(&*(Arc::<str>::from(": the ")), &*(t_64));
t_66 = __nm_cat(&*(t_61), &*(t_65));
r_67 = { let mut __t = r_58; let __v = t_66; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_68 = r_67;
t_70 = 0u64;
t_71 = (t_3.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.templates.template_problems");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_3[__nm_ix(t_70)].clone();
t_73 = a2.f_0.clone();
t_74 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_73));
t_75 = __nm_cat(&*(a1.clone()), &*(t_74));
t_76 = __nm_cat(&*(Arc::<str>::from(": the body ")), &*(t_69));
t_77 = __nm_cat(&*(t_75), &*(t_76));
{ let __v = t_77; __nm_push("strata.kernel.templates.template_problems", &mut t_68, __v); }
t_70 = (t_70).wrapping_add(1u64);
}
t_78 = t_68;
t_80 = 0u64;
t_81 = (t_2.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.templates.template_problems");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_2[__nm_ix(t_80)].clone();
t_83 = a0.f_18.clone();
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstd_Option_b7b7d024::C0 => {
r_86 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
v_84 = __f0.clone();
t_85 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_86 = k_std_map_has_e04d1dcc_u(t_85, v_84, t_79.clone());
}
_ => {
__nm_trap();
}
}
}
t_87 = ((r_86) ^ (1u8));
if (t_87) != 0 {
t_88 = a2.f_0.clone();
t_89 = __nm_cat(&*(Arc::<str>::from(" template ")), &*(t_88));
t_90 = __nm_cat(&*(a1.clone()), &*(t_89));
t_91 = __nm_cat(&*(t_79), &*(Arc::<str>::from(", which the tenant does not define")));
t_92 = __nm_cat(&*(Arc::<str>::from(": the body places the token ")), &*(t_91));
t_93 = __nm_cat(&*(t_90), &*(t_92));
r_94 = { let mut __t = t_78; let __v = t_93; __nm_push("strata.kernel.templates.template_problems", &mut __t, __v); __t };
} else {
r_94 = t_78;
}
t_78 = r_94;
t_80 = (t_80).wrapping_add(1u64);
}
return t_78;
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_UniqueDef) -> Tstrata_types_Result_6575a2b8 {
let mut t_0: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_3: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut t_4: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_5: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_6: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut v_11: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut r_12: u8 = 0u8;
let mut t_13: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_21: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_23: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_24: u8 = 0u8;
let mut t_25: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut t_28: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_29: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>);
let mut t_31: Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<Vec<Tstrata_types_Value>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Value>>) -> Tstd_Ordering>>);
let mut t_32: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut t_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_34: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut t_38: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_39: Tstd_Map_dcadc397 = Tstd_Map_dcadc397::__nm_zero();
let mut r_40: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut r_41: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut r_42: Tstd_Tuple2_aeaa66a0 = Tstd_Tuple2_aeaa66a0::__nm_zero();
let mut t_43: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_6575a2b8 = Tstrata_types_Result_6575a2b8::__nm_zero();
t_0 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(a0, a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C0) };
t_3 = k_std_map_empty_caf3bf6a();
t_4 = Tstd_Tuple2_aeaa66a0 { f_0: t_2, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.transition.duplicate_pair");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_1[__nm_ix(t_7)].clone();
t_10 = t_5.f_0.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_0bd44c96::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_0bd44c96::C1(__f0) => {
v_11 = __f0.clone();
r_12 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_12) != 0 {
r_42 = t_5;
} else {
t_13 = a2.f_1.clone();
t_14 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.transition.duplicate_pair");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
t_20 = k_strata_kernel_state_Record_get_4ef205d7_u(t_6.clone(), t_16);
{ let __v = t_20; __nm_push("strata.kernel.transition.duplicate_pair", &mut t_15, __v); }
t_17 = (t_17).wrapping_add(1u64);
}
x_21 = t_15;
t_23 = { (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_transition_duplicate_pair_0bd8848e_u_l_22(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_24 = k_std_array_any_8ead2542_u(t_23, x_21.clone());
if (t_24) != 0 {
r_41 = t_5;
} else {
t_25 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_26 = k_std_cmp_array_d35884dd(t_25);
t_27 = t_5.f_1.clone();
t_28 = k_std_map_get_15a76b45_u(t_26, t_27, x_21.clone());
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
t_29 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C0) };
t_30 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering> { k_strata_types_Value_cmp_bb1e0072(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Ordering>>) };
t_31 = k_std_cmp_array_d35884dd(t_30);
t_32 = t_5.f_1.clone();
t_33 = t_6.f_0.clone();
t_34 = k_std_map_insert_6c5bc50d_u(t_31, t_32, x_21, t_33);
r_40 = Tstd_Tuple2_aeaa66a0 { f_0: t_29, f_1: t_34 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_35 = __f0.clone();
t_36 = t_6.f_0.clone();
t_37 = Tstd_Tuple2_9d87aac3 { f_0: v_35, f_1: t_36 };
t_38 = Tstd_Option_0bd44c96 { v: Arc::new(__nm_Tstd_Option_0bd44c96::C1(t_37)) };
t_39 = t_5.f_1.clone();
r_40 = Tstd_Tuple2_aeaa66a0 { f_0: t_38, f_1: t_39 };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
}
r_42 = r_41;
}
t_5 = r_42;
t_7 = (t_7).wrapping_add(1u64);
}
t_43 = t_5.f_0.clone();
r_45 = Tstrata_types_Result_6575a2b8 { v: Arc::new(__nm_Tstrata_types_Result_6575a2b8::C0(t_43)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstrata_types_Result_6575a2b8 { v: Arc::new(__nm_Tstrata_types_Result_6575a2b8::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

pub fn k_strata_kernel_transition_duplicate_pair_0bd8848e_u_l_22(mut a0: Tstrata_types_Value) -> u8 {
return k_strata_kernel_types_Value_is_null_1f043704(a0);
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>, mut a2: Tstrata_types_Timestamp) -> Tstrata_types_Result_7bb33e90 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50> = (Arc::new(|_p0: Tstd_Tuple4_28195099| -> Tstrata_types_Result_0a4d4b50 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50>);
let mut t_38: Big = Big::default();
let mut t_39: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
let mut t_42: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut v_43: Tstd_Tuple3_d6c8d38b = Tstd_Tuple3_d6c8d38b::__nm_zero();
let mut t_44: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_50: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_53: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut x_54: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_569: Arc<dyn Fn(Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9> = (Arc::new(|_p0: Tstd_Tuple2_4275d891| -> Tstrata_types_Result_bf6b37d9 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9>);
let mut t_570: Big = Big::default();
let mut t_571: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_572: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut t_573: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_574: u8 = 0u8;
let mut t_575: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_576: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_577: Tstrata_types_Result_eb1aed80 = Tstrata_types_Result_eb1aed80::__nm_zero();
let mut v_578: Tstd_Map_df6a16c2 = Tstd_Map_df6a16c2::__nm_zero();
let mut t_759: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
let mut t_760: Big = Big::default();
let mut t_761: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_762: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_763: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut t_764: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_765: Tstd_Tuple2_8f05bd60 = Tstd_Tuple2_8f05bd60::__nm_zero();
let mut t_766: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_767: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_768: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_769: Tstrata_kernel_transition_Migration = Tstrata_kernel_transition_Migration::__nm_zero();
let mut v_770: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_771: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_772: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_773: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_774: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_775: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut t_776: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_777: Big = Big::default();
let mut t_778: Big = Big::default();
let mut t_779: Arc<str> = Arc::<str>::from("");
let mut t_780: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_781: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_783: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Check> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Check { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Check>);
let mut t_784: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_785: u64 = 0u64;
let mut t_786: u64 = 0u64;
let mut t_788: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_789: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_790: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
let mut v_791: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_792: Tstrata_types_Result_7bb33e90 = Tstrata_types_Result_7bb33e90::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = t_0.f_5.clone();
t_37 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstd_Tuple4_28195099| -> Tstrata_types_Result_0a4d4b50 { k_strata_kernel_transition_plan_migration_8c767184_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50>) };
t_38 = Big::S(0i64);
t_39 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_40 = Arc::new(Vec::<Arc<str>>::new());
t_41 = Tstd_Tuple4_28195099 { f_0: t_38, f_1: x_1.clone(), f_2: t_39, f_3: t_40 };
t_42 = (&*(t_37))(t_41);
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0a4d4b50::C0(__f0) => {
v_43 = __f0.clone();
t_44 = v_43.f_0.clone();
x_45 = k_strata_kernel_schema_TenantSchema_proble_9329b14f(t_44);
t_46 = __nm_bofu((((x_45.len() as u64)) as u128));
t_47 = Big::S(0i64);
t_48 = __nm_beq(t_46, t_47);
if (t_48) != 0 {
t_49 = v_43.f_0.clone();
t_50 = x_1.f_0.clone();
t_51 = t_50.f_0.clone();
t_52 = (t_51).wrapping_add(1u64);
t_53 = Tstrata_types_SchemaVersion { f_0: t_52 };
x_54 = Tstrata_types_TenantSchema { f_0: t_53, ..t_49 };
t_569 = { let __c0 = a1.clone(); let __c1 = x_1.clone(); let __c2 = x_54.clone(); let __c3 = a0.clone(); let __c4 = v_43.f_1.clone(); (Arc::new(move |_a0: Tstd_Tuple2_4275d891| -> Tstrata_types_Result_bf6b37d9 { k_strata_kernel_transition_plan_migration_8c767184_u_l_55(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9>) };
t_570 = Big::S(0i64);
t_571 = k_std_set_empty_1d6acf2c();
t_572 = Tstd_Tuple2_4275d891 { f_0: t_570, f_1: t_571 };
t_573 = (&*(t_569))(t_572);
{ let __nm_s = t_573;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_574 = __f0.clone();
t_575 = k_strata_kernel_transition_touched_objects_1e17e29f_u(x_1.clone(), a1.clone());
x_576 = k_std_set_elements_f0e6db89(t_575);
t_577 = k_strata_kernel_rewrite_plan_moves_853e1f6c_u(a0.clone(), a1.clone(), x_1.clone());
{ let __nm_s = t_577;
match &*__nm_s.v {
__nm_Tstrata_types_Result_eb1aed80::C0(__f0) => {
v_578 = __f0.clone();
t_759 = { let __c0 = x_576; let __c1 = x_54.clone(); let __c2 = x_1; let __c3 = a0; let __c4 = a1; let __c5 = a2; let __c6 = v_578; (Arc::new(move |_a0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { k_strata_kernel_transition_plan_migration_8c767184_u_l_579(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>) };
t_760 = Big::S(0i64);
t_761 = Arc::new(Vec::<Tstd_Tuple2_2095af4f>::new());
t_762 = Arc::new(Vec::<Tstrata_kernel_transition_Violation>::new());
t_763 = Tstd_Tuple3_9e400f66 { f_0: t_760, f_1: t_761, f_2: t_762 };
t_764 = (&*(t_759))(t_763);
{ let __nm_s = t_764;
match &*__nm_s.v {
__nm_Tstrata_types_Result_54386b6a::C0(__f0) => {
v_765 = __f0.clone();
t_766 = v_43.f_2.clone();
t_767 = v_765.f_0.clone();
t_768 = v_765.f_1.clone();
t_769 = Tstrata_kernel_transition_Migration { f_0: x_54, f_1: t_766, f_2: t_767, f_3: t_768 };
r_771 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C0(t_769)) };
}
__nm_Tstrata_types_Result_54386b6a::C1(__f0) => {
v_770 = __f0.clone();
r_771 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_770)) };
}
_ => {
__nm_trap();
}
}
}
r_773 = r_771;
}
__nm_Tstrata_types_Result_eb1aed80::C1(__f0) => {
v_772 = __f0.clone();
r_773 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_772)) };
}
_ => {
__nm_trap();
}
}
}
r_775 = r_773;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_774 = __f0.clone();
r_775 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_774)) };
}
_ => {
__nm_trap();
}
}
}
r_790 = r_775;
} else {
t_776 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_777 = Big::S(0i64);
t_778 = __nm_bofu((((x_45.len() as u64)) as u128));
if (((__nm_blt(t_777.clone(), Big::S(0i64))) | (__nm_ble(t_778, t_777.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_779 = x_45[__nm_ix(((__nm_btos(t_777)) as u64))].clone();
t_780 = k_strata_kernel_intent_DomainError_new_996df661_u(t_776, t_779);
t_781 = v_43.f_1.clone();
t_783 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Check { k_strata_kernel_transition_plan_migration_8c767184_u_l_782(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Check>) };
t_784 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_785 = 0u64;
t_786 = (x_45.len() as u64);
'l_L_787: loop {
__nm_tick("strata.kernel.transition.plan_migration");
if ((((t_785) >= (t_786)) as u8)) != 0 {
break 'l_L_787;
} else {
}
{ let __v = (&*(t_783.clone()))(x_45[__nm_ix(t_785)].clone()); __nm_push("strata.kernel.transition.plan_migration", &mut t_784, __v); }
t_785 = (t_785).wrapping_add(1u64);
}
t_788 = k_std_array_concat_a022c4f7_u(t_781, t_784);
t_789 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_780, t_788);
r_790 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(t_789)) };
}
r_792 = r_790;
}
__nm_Tstrata_types_Result_0a4d4b50::C1(__f0) => {
v_791 = __f0.clone();
r_792 = Tstrata_types_Result_7bb33e90 { v: Arc::new(__nm_Tstrata_types_Result_7bb33e90::C1(v_791)) };
}
_ => {
__nm_trap();
}
}
}
return r_792;
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_2(mut cp_3: Arc<Vec<Tstrata_types_SchemaChange>>, mut a0: Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50 {
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Tstd_Tuple3_d6c8d38b = Tstd_Tuple3_d6c8d38b::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut x_13: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_15: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_16: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Tstd_Tuple4_28195099 = Tstd_Tuple4_28195099::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_35: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut r_36: Tstrata_types_Result_0a4d4b50 = Tstrata_types_Result_0a4d4b50::__nm_zero();
let mut slf: Arc<dyn Fn(Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50> = (Arc::new(|_p0: Tstd_Tuple4_28195099| -> Tstrata_types_Result_0a4d4b50 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50>);
slf = { let __c0 = cp_3.clone(); (Arc::new(move |_a0: Tstd_Tuple4_28195099| -> Tstrata_types_Result_0a4d4b50 { k_strata_kernel_transition_plan_migration_8c767184_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple4_28195099) -> Tstrata_types_Result_0a4d4b50>) };
t_4 = __nm_bofu((((cp_3.len() as u64)) as u128));
t_5 = a0.f_0.clone();
t_6 = __nm_ble(t_4, t_5);
if (t_6) != 0 {
t_7 = a0.f_1.clone();
t_8 = a0.f_2.clone();
t_9 = a0.f_3.clone();
t_10 = Tstd_Tuple3_d6c8d38b { f_0: t_7, f_1: t_8, f_2: t_9 };
r_36 = Tstrata_types_Result_0a4d4b50 { v: Arc::new(__nm_Tstrata_types_Result_0a4d4b50::C0(t_10)) };
} else {
t_11 = a0.f_0.clone();
t_12 = __nm_bofu((((cp_3.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_13 = cp_3[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
t_14 = a0.f_1.clone();
x_15 = k_strata_kernel_transition_apply_change_fec3a354_u(t_14, x_13);
t_16 = x_15.f_0.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_17 = __f0.clone();
t_18 = a0.f_0.clone();
t_19 = Big::S(1i64);
t_20 = __nm_badd(t_18, t_19);
t_21 = x_15.f_1.clone();
t_22 = a0.f_2.clone();
t_23 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("schema:change"), v_17.clone());
t_24 = { let mut __t = t_22; let __v = t_23; __nm_push("strata.kernel.transition.plan_migration", &mut __t, __v); __t };
t_25 = a0.f_3.clone();
t_26 = { let mut __t = t_25; let __v = v_17; __nm_push("strata.kernel.transition.plan_migration", &mut __t, __v); __t };
t_27 = Tstd_Tuple4_28195099 { f_0: t_20, f_1: t_21, f_2: t_24, f_3: t_26 };
r_35 = (&*(slf))(t_27);
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_28 = __f0.clone();
t_29 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C18) };
t_30 = k_strata_kernel_intent_DomainError_new_996df661_u(t_29, v_28.clone());
t_31 = a0.f_2.clone();
t_32 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("schema:change"), v_28);
t_33 = { let mut __t = t_31; let __v = t_32; __nm_push("strata.kernel.transition.plan_migration", &mut __t, __v); __t };
t_34 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_30, t_33);
r_35 = Tstrata_types_Result_0a4d4b50 { v: Arc::new(__nm_Tstrata_types_Result_0a4d4b50::C1(t_34)) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
}
return r_36;
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_55(mut cp_56: Arc<Vec<Tstrata_types_SchemaChange>>, mut cp_209: Tstrata_types_TenantSchema, mut cp_236: Tstrata_types_TenantSchema, mut cp_258: Tstrata_kernel_rules_Lookup, mut cp_304: Arc<Vec<Tstrata_types_Check>>, mut a0: Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9 {
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut x_62: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_69: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_76: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_79: Arc<str> = Arc::<str>::from("");
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_82: u8 = 0u8;
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_87: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_94: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_101: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_103: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut t_107: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_108: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_109: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_114: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_115: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_116: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut t_119: Big = Big::default();
let mut t_120: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_121: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_122: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_123: Big = Big::default();
let mut t_124: Big = Big::default();
let mut t_125: Big = Big::default();
let mut t_126: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_127: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_128: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_129: Big = Big::default();
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_133: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_134: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_135: Big = Big::default();
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_139: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_140: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_141: Big = Big::default();
let mut t_142: Big = Big::default();
let mut t_143: Big = Big::default();
let mut t_144: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_145: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_146: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_147: Big = Big::default();
let mut t_148: Big = Big::default();
let mut t_149: Big = Big::default();
let mut t_150: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_151: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_152: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_153: Big = Big::default();
let mut t_154: Big = Big::default();
let mut t_155: Big = Big::default();
let mut t_156: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_157: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_158: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_159: Big = Big::default();
let mut t_160: Big = Big::default();
let mut t_161: Big = Big::default();
let mut t_162: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_163: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_164: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_165: Big = Big::default();
let mut t_166: Big = Big::default();
let mut t_167: Big = Big::default();
let mut t_168: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_169: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_170: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_171: Big = Big::default();
let mut t_172: Big = Big::default();
let mut t_173: Big = Big::default();
let mut t_174: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_175: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_176: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_177: Big = Big::default();
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_181: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_182: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_183: Big = Big::default();
let mut t_184: Big = Big::default();
let mut t_185: Big = Big::default();
let mut t_186: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_187: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_188: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_189: Big = Big::default();
let mut t_190: Big = Big::default();
let mut t_191: Big = Big::default();
let mut t_192: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_193: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_194: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_195: Big = Big::default();
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_199: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_200: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut t_203: Big = Big::default();
let mut t_204: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_205: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_206: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_207: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_208: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_210: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_211: u8 = 0u8;
let mut t_212: u8 = 0u8;
let mut t_213: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_214: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>>);
let mut t_215: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_216: Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8e4bc183| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>);
let mut t_217: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_218: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_219: Tstd_Tuple2_8e4bc183 = Tstd_Tuple2_8e4bc183::__nm_zero();
let mut t_220: u8 = 0u8;
let mut t_221: u8 = 0u8;
let mut t_222: Big = Big::default();
let mut t_223: Big = Big::default();
let mut t_224: Big = Big::default();
let mut t_225: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_226: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut t_227: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_228: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>>);
let mut t_229: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_230: Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8e4bc183| -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Arc<dyn Fn(Tstd_Tuple2_8e4bc183) -> Tstd_Ordering>>);
let mut t_231: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_232: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_233: Tstd_Tuple2_8e4bc183 = Tstd_Tuple2_8e4bc183::__nm_zero();
let mut x_234: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_235: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_237: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_238: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_239: Big = Big::default();
let mut t_240: Big = Big::default();
let mut t_241: Big = Big::default();
let mut t_242: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_243: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_244: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_245: Big = Big::default();
let mut t_246: Big = Big::default();
let mut t_247: Big = Big::default();
let mut t_248: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_249: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_250: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_251: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_252: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut t_253: Big = Big::default();
let mut t_254: Big = Big::default();
let mut t_255: Big = Big::default();
let mut t_256: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_257: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_259: Tstrata_types_Result_6575a2b8 = Tstrata_types_Result_6575a2b8::__nm_zero();
let mut v_260: Tstd_Option_0bd44c96 = Tstd_Option_0bd44c96::__nm_zero();
let mut t_261: Big = Big::default();
let mut t_262: Big = Big::default();
let mut t_263: Big = Big::default();
let mut t_264: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_265: Tstd_Tuple2_9d87aac3 = Tstd_Tuple2_9d87aac3::__nm_zero();
let mut t_266: Arc<str> = Arc::<str>::from("");
let mut t_267: Arc<str> = Arc::<str>::from("");
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut x_271: Arc<str> = Arc::<str>::from("");
let mut t_272: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_273: u64 = 0u64;
let mut t_274: Big = Big::default();
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut t_278: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_279: u64 = 0u64;
let mut t_280: Big = Big::default();
let mut t_281: Arc<str> = Arc::<str>::from("");
let mut t_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<str> = Arc::<str>::from("");
let mut t_284: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_285: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_286: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_287: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_288: u64 = 0u64;
let mut t_289: u64 = 0u64;
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut v_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut r_296: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_297: Arc<str> = Arc::<str>::from("");
let mut r_298: Arc<str> = Arc::<str>::from("");
let mut x_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_301: Arc<str> = Arc::<str>::from("");
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_305: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_306: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_307: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_308: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_309: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_310: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_311: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_312: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_313: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_314: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_315: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_316: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_317: Big = Big::default();
let mut t_318: Big = Big::default();
let mut t_319: Big = Big::default();
let mut t_320: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_321: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_322: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_323: Big = Big::default();
let mut t_324: Big = Big::default();
let mut t_325: Big = Big::default();
let mut t_326: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_327: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_328: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_329: Big = Big::default();
let mut t_330: Big = Big::default();
let mut t_331: Big = Big::default();
let mut t_332: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_333: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_334: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_335: Big = Big::default();
let mut t_336: Big = Big::default();
let mut t_337: Big = Big::default();
let mut t_338: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_339: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_340: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_341: Big = Big::default();
let mut t_342: Big = Big::default();
let mut t_343: Big = Big::default();
let mut t_344: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_345: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_346: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_347: Big = Big::default();
let mut t_348: Big = Big::default();
let mut t_349: Big = Big::default();
let mut t_350: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_351: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_352: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_353: Big = Big::default();
let mut t_354: Big = Big::default();
let mut t_355: Big = Big::default();
let mut t_356: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_357: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_358: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_359: Big = Big::default();
let mut t_360: Big = Big::default();
let mut t_361: Big = Big::default();
let mut t_362: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_363: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_364: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_365: Big = Big::default();
let mut t_366: Big = Big::default();
let mut t_367: Big = Big::default();
let mut t_368: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_369: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_370: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_371: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_372: Big = Big::default();
let mut t_373: Big = Big::default();
let mut t_374: Big = Big::default();
let mut t_375: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_376: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_377: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_378: Big = Big::default();
let mut t_379: Big = Big::default();
let mut t_380: Big = Big::default();
let mut t_381: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_382: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_383: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_384: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_385: Big = Big::default();
let mut t_386: Big = Big::default();
let mut t_387: Big = Big::default();
let mut t_388: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_389: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_390: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_391: Big = Big::default();
let mut t_392: Big = Big::default();
let mut t_393: Big = Big::default();
let mut t_394: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_395: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_396: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_397: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_398: Big = Big::default();
let mut t_399: Big = Big::default();
let mut t_400: Big = Big::default();
let mut t_401: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_402: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_403: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_404: Big = Big::default();
let mut t_405: Big = Big::default();
let mut t_406: Big = Big::default();
let mut t_407: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_408: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_409: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_410: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_411: Big = Big::default();
let mut t_412: Big = Big::default();
let mut t_413: Big = Big::default();
let mut t_414: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_415: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_416: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_417: Big = Big::default();
let mut t_418: Big = Big::default();
let mut t_419: Big = Big::default();
let mut t_420: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_421: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_422: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_423: u8 = 0u8;
let mut t_424: Big = Big::default();
let mut t_425: Big = Big::default();
let mut t_426: Big = Big::default();
let mut t_427: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_428: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_429: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_430: Big = Big::default();
let mut t_431: Big = Big::default();
let mut t_432: Big = Big::default();
let mut t_433: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_434: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_435: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_436: Big = Big::default();
let mut t_437: Big = Big::default();
let mut t_438: Big = Big::default();
let mut t_439: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_440: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_441: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_442: Big = Big::default();
let mut t_443: Big = Big::default();
let mut t_444: Big = Big::default();
let mut t_445: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_446: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_447: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_448: Big = Big::default();
let mut t_449: Big = Big::default();
let mut t_450: Big = Big::default();
let mut t_451: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_452: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_453: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_454: Big = Big::default();
let mut t_455: Big = Big::default();
let mut t_456: Big = Big::default();
let mut t_457: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_458: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_459: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_460: Big = Big::default();
let mut t_461: Big = Big::default();
let mut t_462: Big = Big::default();
let mut t_463: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_464: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_465: Arc<str> = Arc::<str>::from("");
let mut t_466: Big = Big::default();
let mut t_467: Big = Big::default();
let mut t_468: Big = Big::default();
let mut t_469: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_470: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_471: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_472: Big = Big::default();
let mut t_473: Big = Big::default();
let mut t_474: Big = Big::default();
let mut t_475: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_476: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_477: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_478: Big = Big::default();
let mut t_479: Big = Big::default();
let mut t_480: Big = Big::default();
let mut t_481: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_482: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_483: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_484: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_485: Big = Big::default();
let mut t_486: Big = Big::default();
let mut t_487: Big = Big::default();
let mut t_488: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_489: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_490: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_491: Big = Big::default();
let mut t_492: Big = Big::default();
let mut t_493: Big = Big::default();
let mut t_494: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_495: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_496: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_497: Big = Big::default();
let mut t_498: Big = Big::default();
let mut t_499: Big = Big::default();
let mut t_500: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_501: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_502: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_503: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_504: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_505: Big = Big::default();
let mut t_506: Big = Big::default();
let mut t_507: Big = Big::default();
let mut t_508: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_509: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_510: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_511: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_512: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_513: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_514: Big = Big::default();
let mut t_515: Big = Big::default();
let mut t_516: Big = Big::default();
let mut t_517: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_518: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_519: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_520: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_521: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_522: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_523: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_524: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_525: Big = Big::default();
let mut t_526: Big = Big::default();
let mut t_527: Big = Big::default();
let mut t_528: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_529: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_530: Arc<str> = Arc::<str>::from("");
let mut v_531: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_532: Big = Big::default();
let mut t_533: Big = Big::default();
let mut t_534: Big = Big::default();
let mut t_535: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_536: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_537: Arc<str> = Arc::<str>::from("");
let mut t_538: Big = Big::default();
let mut t_539: Big = Big::default();
let mut t_540: Big = Big::default();
let mut t_541: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_542: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_543: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_544: Big = Big::default();
let mut t_545: Big = Big::default();
let mut t_546: Big = Big::default();
let mut t_547: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_548: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_549: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_550: Big = Big::default();
let mut t_551: Big = Big::default();
let mut t_552: Big = Big::default();
let mut t_553: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_554: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_555: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_556: Big = Big::default();
let mut t_557: Big = Big::default();
let mut t_558: Big = Big::default();
let mut t_559: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_560: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut v_561: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_562: Big = Big::default();
let mut t_563: Big = Big::default();
let mut t_564: Big = Big::default();
let mut t_565: Tstd_Set_aa86391c = Tstd_Set_aa86391c::__nm_zero();
let mut t_566: Tstd_Tuple2_4275d891 = Tstd_Tuple2_4275d891::__nm_zero();
let mut r_567: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut r_568: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut slf: Arc<dyn Fn(Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9> = (Arc::new(|_p0: Tstd_Tuple2_4275d891| -> Tstrata_types_Result_bf6b37d9 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9>);
slf = { let __c0 = cp_56.clone(); let __c1 = cp_209.clone(); let __c2 = cp_236.clone(); let __c3 = cp_258.clone(); let __c4 = cp_304.clone(); (Arc::new(move |_a0: Tstd_Tuple2_4275d891| -> Tstrata_types_Result_bf6b37d9 { k_strata_kernel_transition_plan_migration_8c767184_u_l_55(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_4275d891) -> Tstrata_types_Result_bf6b37d9>) };
t_57 = __nm_bofu((((cp_56.len() as u64)) as u128));
t_58 = a0.f_0.clone();
t_59 = __nm_ble(t_57, t_58);
if (t_59) != 0 {
r_568 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
t_60 = a0.f_0.clone();
t_61 = __nm_bofu((((cp_56.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (__nm_ble(t_61, t_60.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_62 = cp_56[__nm_ix(((__nm_btos(t_60)) as u64))].clone();
{ let __nm_s = x_62;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
t_65 = a0.f_0.clone();
t_66 = Big::S(1i64);
t_67 = __nm_badd(t_65, t_66);
t_68 = a0.f_1.clone();
t_69 = Tstd_Tuple2_4275d891 { f_0: t_67, f_1: t_68 };
r_567 = (&*(slf))(t_69);
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
t_72 = a0.f_0.clone();
t_73 = Big::S(1i64);
t_74 = __nm_badd(t_72, t_73);
t_75 = a0.f_1.clone();
t_76 = Tstd_Tuple2_4275d891 { f_0: t_74, f_1: t_75 };
r_567 = (&*(slf))(t_76);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
v_79 = __f2.clone();
v_80 = __f3.clone();
v_81 = __f4.clone();
v_82 = __f5.clone();
t_83 = a0.f_0.clone();
t_84 = Big::S(1i64);
t_85 = __nm_badd(t_83, t_84);
t_86 = a0.f_1.clone();
t_87 = Tstd_Tuple2_4275d891 { f_0: t_85, f_1: t_86 };
r_567 = (&*(slf))(t_87);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
t_90 = a0.f_0.clone();
t_91 = Big::S(1i64);
t_92 = __nm_badd(t_90, t_91);
t_93 = a0.f_1.clone();
t_94 = Tstd_Tuple2_4275d891 { f_0: t_92, f_1: t_93 };
r_567 = (&*(slf))(t_94);
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
t_97 = a0.f_0.clone();
t_98 = Big::S(1i64);
t_99 = __nm_badd(t_97, t_98);
t_100 = a0.f_1.clone();
t_101 = Tstd_Tuple2_4275d891 { f_0: t_99, f_1: t_100 };
r_567 = (&*(slf))(t_101);
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_102 = __f0.clone();
v_103 = __f1.clone();
t_104 = a0.f_0.clone();
t_105 = Big::S(1i64);
t_106 = __nm_badd(t_104, t_105);
t_107 = a0.f_1.clone();
t_108 = Tstd_Tuple2_4275d891 { f_0: t_106, f_1: t_107 };
r_567 = (&*(slf))(t_108);
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_109 = __f0.clone();
t_110 = a0.f_0.clone();
t_111 = Big::S(1i64);
t_112 = __nm_badd(t_110, t_111);
t_113 = a0.f_1.clone();
t_114 = Tstd_Tuple2_4275d891 { f_0: t_112, f_1: t_113 };
r_567 = (&*(slf))(t_114);
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
t_117 = a0.f_0.clone();
t_118 = Big::S(1i64);
t_119 = __nm_badd(t_117, t_118);
t_120 = a0.f_1.clone();
t_121 = Tstd_Tuple2_4275d891 { f_0: t_119, f_1: t_120 };
r_567 = (&*(slf))(t_121);
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_122 = __f0.clone();
t_123 = a0.f_0.clone();
t_124 = Big::S(1i64);
t_125 = __nm_badd(t_123, t_124);
t_126 = a0.f_1.clone();
t_127 = Tstd_Tuple2_4275d891 { f_0: t_125, f_1: t_126 };
r_567 = (&*(slf))(t_127);
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_128 = __f0.clone();
t_129 = a0.f_0.clone();
t_130 = Big::S(1i64);
t_131 = __nm_badd(t_129, t_130);
t_132 = a0.f_1.clone();
t_133 = Tstd_Tuple2_4275d891 { f_0: t_131, f_1: t_132 };
r_567 = (&*(slf))(t_133);
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_134 = __f0.clone();
t_135 = a0.f_0.clone();
t_136 = Big::S(1i64);
t_137 = __nm_badd(t_135, t_136);
t_138 = a0.f_1.clone();
t_139 = Tstd_Tuple2_4275d891 { f_0: t_137, f_1: t_138 };
r_567 = (&*(slf))(t_139);
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_140 = __f0.clone();
t_141 = a0.f_0.clone();
t_142 = Big::S(1i64);
t_143 = __nm_badd(t_141, t_142);
t_144 = a0.f_1.clone();
t_145 = Tstd_Tuple2_4275d891 { f_0: t_143, f_1: t_144 };
r_567 = (&*(slf))(t_145);
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_146 = __f0.clone();
t_147 = a0.f_0.clone();
t_148 = Big::S(1i64);
t_149 = __nm_badd(t_147, t_148);
t_150 = a0.f_1.clone();
t_151 = Tstd_Tuple2_4275d891 { f_0: t_149, f_1: t_150 };
r_567 = (&*(slf))(t_151);
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_152 = __f0.clone();
t_153 = a0.f_0.clone();
t_154 = Big::S(1i64);
t_155 = __nm_badd(t_153, t_154);
t_156 = a0.f_1.clone();
t_157 = Tstd_Tuple2_4275d891 { f_0: t_155, f_1: t_156 };
r_567 = (&*(slf))(t_157);
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_158 = __f0.clone();
t_159 = a0.f_0.clone();
t_160 = Big::S(1i64);
t_161 = __nm_badd(t_159, t_160);
t_162 = a0.f_1.clone();
t_163 = Tstd_Tuple2_4275d891 { f_0: t_161, f_1: t_162 };
r_567 = (&*(slf))(t_163);
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_164 = __f0.clone();
t_165 = a0.f_0.clone();
t_166 = Big::S(1i64);
t_167 = __nm_badd(t_165, t_166);
t_168 = a0.f_1.clone();
t_169 = Tstd_Tuple2_4275d891 { f_0: t_167, f_1: t_168 };
r_567 = (&*(slf))(t_169);
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_170 = __f0.clone();
t_171 = a0.f_0.clone();
t_172 = Big::S(1i64);
t_173 = __nm_badd(t_171, t_172);
t_174 = a0.f_1.clone();
t_175 = Tstd_Tuple2_4275d891 { f_0: t_173, f_1: t_174 };
r_567 = (&*(slf))(t_175);
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_176 = __f0.clone();
t_177 = a0.f_0.clone();
t_178 = Big::S(1i64);
t_179 = __nm_badd(t_177, t_178);
t_180 = a0.f_1.clone();
t_181 = Tstd_Tuple2_4275d891 { f_0: t_179, f_1: t_180 };
r_567 = (&*(slf))(t_181);
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_182 = __f0.clone();
t_183 = a0.f_0.clone();
t_184 = Big::S(1i64);
t_185 = __nm_badd(t_183, t_184);
t_186 = a0.f_1.clone();
t_187 = Tstd_Tuple2_4275d891 { f_0: t_185, f_1: t_186 };
r_567 = (&*(slf))(t_187);
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_188 = __f0.clone();
t_189 = a0.f_0.clone();
t_190 = Big::S(1i64);
t_191 = __nm_badd(t_189, t_190);
t_192 = a0.f_1.clone();
t_193 = Tstd_Tuple2_4275d891 { f_0: t_191, f_1: t_192 };
r_567 = (&*(slf))(t_193);
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_194 = __f0.clone();
t_195 = a0.f_0.clone();
t_196 = Big::S(1i64);
t_197 = __nm_badd(t_195, t_196);
t_198 = a0.f_1.clone();
t_199 = Tstd_Tuple2_4275d891 { f_0: t_197, f_1: t_198 };
r_567 = (&*(slf))(t_199);
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_200 = __f0.clone();
t_201 = a0.f_0.clone();
t_202 = Big::S(1i64);
t_203 = __nm_badd(t_201, t_202);
t_204 = a0.f_1.clone();
t_205 = Tstd_Tuple2_4275d891 { f_0: t_203, f_1: t_204 };
r_567 = (&*(slf))(t_205);
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
t_208 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_210 = cp_209.f_1.clone();
t_211 = k_std_map_has_603daa88_u(t_208, t_210, v_206.clone());
t_212 = ((t_211) ^ (1u8));
t_213 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_214 = k_std_Tuple2_cmp_f1d7ef96(t_213);
t_215 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_216 = (&*(t_214))(t_215);
t_217 = a0.f_1.clone();
t_218 = v_207.f_0.clone();
t_219 = Tstd_Tuple2_8e4bc183 { f_0: v_206.clone(), f_1: t_218 };
t_220 = k_std_set_has_4a22a819_u(t_216, t_217, t_219);
t_221 = ((t_212) | (t_220));
if (t_221) != 0 {
t_222 = a0.f_0.clone();
t_223 = Big::S(1i64);
t_224 = __nm_badd(t_222, t_223);
t_225 = a0.f_1.clone();
t_226 = Tstd_Tuple2_4275d891 { f_0: t_224, f_1: t_225 };
r_314 = (&*(slf))(t_226);
} else {
t_227 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_228 = k_std_Tuple2_cmp_f1d7ef96(t_227);
t_229 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_230 = (&*(t_228))(t_229);
t_231 = a0.f_1.clone();
t_232 = v_207.f_0.clone();
t_233 = Tstd_Tuple2_8e4bc183 { f_0: v_206.clone(), f_1: t_232 };
x_234 = k_std_set_insert_9f66e4b5_u(t_230, t_231, t_233);
t_235 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_237 = cp_236.f_1.clone();
t_238 = k_std_map_get_72d7be2b_u(t_235, t_237, v_206.clone());
{ let __nm_s = t_238;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_239 = a0.f_0.clone();
t_240 = Big::S(1i64);
t_241 = __nm_badd(t_239, t_240);
t_242 = Tstd_Tuple2_4275d891 { f_0: t_241, f_1: x_234 };
r_313 = (&*(slf))(t_242);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_243 = __f0.clone();
t_244 = v_243.f_8.clone();
{ let __nm_s = t_244;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
t_245 = a0.f_0.clone();
t_246 = Big::S(1i64);
t_247 = __nm_badd(t_245, t_246);
t_248 = Tstd_Tuple2_4275d891 { f_0: t_247, f_1: x_234 };
r_312 = (&*(slf))(t_248);
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_249 = __f0.clone();
t_250 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_251 = v_207.f_0.clone();
t_252 = k_std_map_get_ef65bc55_u(t_250, v_249, t_251);
{ let __nm_s = t_252;
match &*__nm_s.v {
__nm_Tstd_Option_6ec737ea::C0 => {
t_253 = a0.f_0.clone();
t_254 = Big::S(1i64);
t_255 = __nm_badd(t_253, t_254);
t_256 = Tstd_Tuple2_4275d891 { f_0: t_255, f_1: x_234 };
r_311 = (&*(slf))(t_256);
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_257 = __f0.clone();
t_259 = k_strata_kernel_transition_duplicate_pair_0bd8848e_u(cp_258, v_206.clone(), v_257.clone());
{ let __nm_s = t_259;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6575a2b8::C0(__f0) => {
v_260 = __f0.clone();
{ let __nm_s = v_260;
match &*__nm_s.v {
__nm_Tstd_Option_0bd44c96::C0 => {
t_261 = a0.f_0.clone();
t_262 = Big::S(1i64);
t_263 = __nm_badd(t_261, t_262);
t_264 = Tstd_Tuple2_4275d891 { f_0: t_263, f_1: x_234 };
r_308 = (&*(slf))(t_264);
}
__nm_Tstd_Option_0bd44c96::C1(__f0) => {
v_265 = __f0.clone();
t_266 = v_206.f_0.clone();
t_267 = __nm_cat(&*(Arc::<str>::from("unique:")), &*(t_266));
t_268 = __nm_cat(&*(t_267), &*(Arc::<str>::from(".")));
t_269 = v_257.f_0.clone();
t_270 = t_269.f_0.clone();
x_271 = __nm_cat(&*(t_268), &*(t_270));
t_272 = v_265.f_0.clone();
t_273 = t_272.f_0.clone();
t_274 = __nm_bofu(((t_273) as u128));
t_275 = __nm_bdec(t_274);
t_276 = __nm_cat(&*(Arc::<str>::from("records ")), &*(t_275));
t_277 = __nm_cat(&*(t_276), &*(Arc::<str>::from(" and ")));
t_278 = v_265.f_1.clone();
t_279 = t_278.f_0.clone();
t_280 = __nm_bofu(((t_279) as u128));
t_281 = __nm_bdec(t_280);
t_282 = __nm_cat(&*(t_277), &*(t_281));
t_283 = __nm_cat(&*(t_282), &*(Arc::<str>::from(" have the same values in ")));
t_284 = v_257.f_1.clone();
t_285 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_286 = t_285;
t_288 = 0u64;
t_289 = (t_284.len() as u64);
'l_L_290: loop {
__nm_tick("strata.kernel.transition.plan_migration");
if ((((t_288) >= (t_289)) as u8)) != 0 {
break 'l_L_290;
} else {
}
t_287 = t_284[__nm_ix(t_288)].clone();
{ let __nm_s = t_286;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_291 = t_287.f_0.clone();
r_296 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_291)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_292 = __f0.clone();
t_293 = t_287.f_0.clone();
t_294 = __nm_cat(&*(Arc::<str>::from(", ")), &*(t_293));
t_295 = __nm_cat(&*(v_292), &*(t_294));
r_296 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_295)) };
}
_ => {
__nm_trap();
}
}
}
t_286 = r_296;
t_288 = (t_288).wrapping_add(1u64);
}
{ let __nm_s = t_286;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_298 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_297 = __f0.clone();
r_298 = v_297;
}
_ => {
__nm_trap();
}
}
}
x_299 = __nm_cat(&*(t_283), &*(r_298));
t_300 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C12) };
t_301 = __nm_cat(&*(x_271.clone()), &*(Arc::<str>::from(": ")));
t_302 = __nm_cat(&*(t_301), &*(x_299.clone()));
t_303 = k_strata_kernel_intent_DomainError_new_996df661_u(t_300, t_302);
t_305 = k_strata_kernel_intent_Check_fail_a37ca752_u(x_271, x_299);
t_306 = { let mut __t = cp_304; let __v = t_305; __nm_push("strata.kernel.transition.plan_migration", &mut __t, __v); __t };
t_307 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_303, t_306);
r_308 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_307)) };
}
_ => {
__nm_trap();
}
}
}
r_310 = r_308;
}
__nm_Tstrata_types_Result_6575a2b8::C1(__f0) => {
v_309 = __f0.clone();
r_310 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_309)) };
}
_ => {
__nm_trap();
}
}
}
r_311 = r_310;
}
_ => {
__nm_trap();
}
}
}
r_312 = r_311;
}
_ => {
__nm_trap();
}
}
}
r_313 = r_312;
}
_ => {
__nm_trap();
}
}
}
r_314 = r_313;
}
r_567 = r_314;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_315 = __f0.clone();
v_316 = __f1.clone();
t_317 = a0.f_0.clone();
t_318 = Big::S(1i64);
t_319 = __nm_badd(t_317, t_318);
t_320 = a0.f_1.clone();
t_321 = Tstd_Tuple2_4275d891 { f_0: t_319, f_1: t_320 };
r_567 = (&*(slf))(t_321);
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_322 = __f0.clone();
t_323 = a0.f_0.clone();
t_324 = Big::S(1i64);
t_325 = __nm_badd(t_323, t_324);
t_326 = a0.f_1.clone();
t_327 = Tstd_Tuple2_4275d891 { f_0: t_325, f_1: t_326 };
r_567 = (&*(slf))(t_327);
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_328 = __f0.clone();
t_329 = a0.f_0.clone();
t_330 = Big::S(1i64);
t_331 = __nm_badd(t_329, t_330);
t_332 = a0.f_1.clone();
t_333 = Tstd_Tuple2_4275d891 { f_0: t_331, f_1: t_332 };
r_567 = (&*(slf))(t_333);
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_334 = __f0.clone();
t_335 = a0.f_0.clone();
t_336 = Big::S(1i64);
t_337 = __nm_badd(t_335, t_336);
t_338 = a0.f_1.clone();
t_339 = Tstd_Tuple2_4275d891 { f_0: t_337, f_1: t_338 };
r_567 = (&*(slf))(t_339);
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_340 = __f0.clone();
t_341 = a0.f_0.clone();
t_342 = Big::S(1i64);
t_343 = __nm_badd(t_341, t_342);
t_344 = a0.f_1.clone();
t_345 = Tstd_Tuple2_4275d891 { f_0: t_343, f_1: t_344 };
r_567 = (&*(slf))(t_345);
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_346 = __f0.clone();
t_347 = a0.f_0.clone();
t_348 = Big::S(1i64);
t_349 = __nm_badd(t_347, t_348);
t_350 = a0.f_1.clone();
t_351 = Tstd_Tuple2_4275d891 { f_0: t_349, f_1: t_350 };
r_567 = (&*(slf))(t_351);
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_352 = __f0.clone();
t_353 = a0.f_0.clone();
t_354 = Big::S(1i64);
t_355 = __nm_badd(t_353, t_354);
t_356 = a0.f_1.clone();
t_357 = Tstd_Tuple2_4275d891 { f_0: t_355, f_1: t_356 };
r_567 = (&*(slf))(t_357);
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_358 = __f0.clone();
t_359 = a0.f_0.clone();
t_360 = Big::S(1i64);
t_361 = __nm_badd(t_359, t_360);
t_362 = a0.f_1.clone();
t_363 = Tstd_Tuple2_4275d891 { f_0: t_361, f_1: t_362 };
r_567 = (&*(slf))(t_363);
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_364 = __f0.clone();
t_365 = a0.f_0.clone();
t_366 = Big::S(1i64);
t_367 = __nm_badd(t_365, t_366);
t_368 = a0.f_1.clone();
t_369 = Tstd_Tuple2_4275d891 { f_0: t_367, f_1: t_368 };
r_567 = (&*(slf))(t_369);
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_370 = __f0.clone();
v_371 = __f1.clone();
t_372 = a0.f_0.clone();
t_373 = Big::S(1i64);
t_374 = __nm_badd(t_372, t_373);
t_375 = a0.f_1.clone();
t_376 = Tstd_Tuple2_4275d891 { f_0: t_374, f_1: t_375 };
r_567 = (&*(slf))(t_376);
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_377 = __f0.clone();
t_378 = a0.f_0.clone();
t_379 = Big::S(1i64);
t_380 = __nm_badd(t_378, t_379);
t_381 = a0.f_1.clone();
t_382 = Tstd_Tuple2_4275d891 { f_0: t_380, f_1: t_381 };
r_567 = (&*(slf))(t_382);
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_383 = __f0.clone();
v_384 = __f1.clone();
t_385 = a0.f_0.clone();
t_386 = Big::S(1i64);
t_387 = __nm_badd(t_385, t_386);
t_388 = a0.f_1.clone();
t_389 = Tstd_Tuple2_4275d891 { f_0: t_387, f_1: t_388 };
r_567 = (&*(slf))(t_389);
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_390 = __f0.clone();
t_391 = a0.f_0.clone();
t_392 = Big::S(1i64);
t_393 = __nm_badd(t_391, t_392);
t_394 = a0.f_1.clone();
t_395 = Tstd_Tuple2_4275d891 { f_0: t_393, f_1: t_394 };
r_567 = (&*(slf))(t_395);
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_396 = __f0.clone();
v_397 = __f1.clone();
t_398 = a0.f_0.clone();
t_399 = Big::S(1i64);
t_400 = __nm_badd(t_398, t_399);
t_401 = a0.f_1.clone();
t_402 = Tstd_Tuple2_4275d891 { f_0: t_400, f_1: t_401 };
r_567 = (&*(slf))(t_402);
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_403 = __f0.clone();
t_404 = a0.f_0.clone();
t_405 = Big::S(1i64);
t_406 = __nm_badd(t_404, t_405);
t_407 = a0.f_1.clone();
t_408 = Tstd_Tuple2_4275d891 { f_0: t_406, f_1: t_407 };
r_567 = (&*(slf))(t_408);
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_409 = __f0.clone();
v_410 = __f1.clone();
t_411 = a0.f_0.clone();
t_412 = Big::S(1i64);
t_413 = __nm_badd(t_411, t_412);
t_414 = a0.f_1.clone();
t_415 = Tstd_Tuple2_4275d891 { f_0: t_413, f_1: t_414 };
r_567 = (&*(slf))(t_415);
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_416 = __f0.clone();
t_417 = a0.f_0.clone();
t_418 = Big::S(1i64);
t_419 = __nm_badd(t_417, t_418);
t_420 = a0.f_1.clone();
t_421 = Tstd_Tuple2_4275d891 { f_0: t_419, f_1: t_420 };
r_567 = (&*(slf))(t_421);
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_422 = __f0.clone();
v_423 = __f1.clone();
t_424 = a0.f_0.clone();
t_425 = Big::S(1i64);
t_426 = __nm_badd(t_424, t_425);
t_427 = a0.f_1.clone();
t_428 = Tstd_Tuple2_4275d891 { f_0: t_426, f_1: t_427 };
r_567 = (&*(slf))(t_428);
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_429 = __f0.clone();
t_430 = a0.f_0.clone();
t_431 = Big::S(1i64);
t_432 = __nm_badd(t_430, t_431);
t_433 = a0.f_1.clone();
t_434 = Tstd_Tuple2_4275d891 { f_0: t_432, f_1: t_433 };
r_567 = (&*(slf))(t_434);
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_435 = __f0.clone();
t_436 = a0.f_0.clone();
t_437 = Big::S(1i64);
t_438 = __nm_badd(t_436, t_437);
t_439 = a0.f_1.clone();
t_440 = Tstd_Tuple2_4275d891 { f_0: t_438, f_1: t_439 };
r_567 = (&*(slf))(t_440);
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_441 = __f0.clone();
t_442 = a0.f_0.clone();
t_443 = Big::S(1i64);
t_444 = __nm_badd(t_442, t_443);
t_445 = a0.f_1.clone();
t_446 = Tstd_Tuple2_4275d891 { f_0: t_444, f_1: t_445 };
r_567 = (&*(slf))(t_446);
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_447 = __f0.clone();
t_448 = a0.f_0.clone();
t_449 = Big::S(1i64);
t_450 = __nm_badd(t_448, t_449);
t_451 = a0.f_1.clone();
t_452 = Tstd_Tuple2_4275d891 { f_0: t_450, f_1: t_451 };
r_567 = (&*(slf))(t_452);
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_453 = __f0.clone();
t_454 = a0.f_0.clone();
t_455 = Big::S(1i64);
t_456 = __nm_badd(t_454, t_455);
t_457 = a0.f_1.clone();
t_458 = Tstd_Tuple2_4275d891 { f_0: t_456, f_1: t_457 };
r_567 = (&*(slf))(t_458);
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_459 = __f0.clone();
t_460 = a0.f_0.clone();
t_461 = Big::S(1i64);
t_462 = __nm_badd(t_460, t_461);
t_463 = a0.f_1.clone();
t_464 = Tstd_Tuple2_4275d891 { f_0: t_462, f_1: t_463 };
r_567 = (&*(slf))(t_464);
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_465 = __f0.clone();
t_466 = a0.f_0.clone();
t_467 = Big::S(1i64);
t_468 = __nm_badd(t_466, t_467);
t_469 = a0.f_1.clone();
t_470 = Tstd_Tuple2_4275d891 { f_0: t_468, f_1: t_469 };
r_567 = (&*(slf))(t_470);
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_471 = __f0.clone();
t_472 = a0.f_0.clone();
t_473 = Big::S(1i64);
t_474 = __nm_badd(t_472, t_473);
t_475 = a0.f_1.clone();
t_476 = Tstd_Tuple2_4275d891 { f_0: t_474, f_1: t_475 };
r_567 = (&*(slf))(t_476);
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_477 = __f0.clone();
t_478 = a0.f_0.clone();
t_479 = Big::S(1i64);
t_480 = __nm_badd(t_478, t_479);
t_481 = a0.f_1.clone();
t_482 = Tstd_Tuple2_4275d891 { f_0: t_480, f_1: t_481 };
r_567 = (&*(slf))(t_482);
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_483 = __f0.clone();
v_484 = __f1.clone();
t_485 = a0.f_0.clone();
t_486 = Big::S(1i64);
t_487 = __nm_badd(t_485, t_486);
t_488 = a0.f_1.clone();
t_489 = Tstd_Tuple2_4275d891 { f_0: t_487, f_1: t_488 };
r_567 = (&*(slf))(t_489);
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_490 = __f0.clone();
t_491 = a0.f_0.clone();
t_492 = Big::S(1i64);
t_493 = __nm_badd(t_491, t_492);
t_494 = a0.f_1.clone();
t_495 = Tstd_Tuple2_4275d891 { f_0: t_493, f_1: t_494 };
r_567 = (&*(slf))(t_495);
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_496 = __f0.clone();
t_497 = a0.f_0.clone();
t_498 = Big::S(1i64);
t_499 = __nm_badd(t_497, t_498);
t_500 = a0.f_1.clone();
t_501 = Tstd_Tuple2_4275d891 { f_0: t_499, f_1: t_500 };
r_567 = (&*(slf))(t_501);
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_502 = __f0.clone();
v_503 = __f1.clone();
v_504 = __f2.clone();
t_505 = a0.f_0.clone();
t_506 = Big::S(1i64);
t_507 = __nm_badd(t_505, t_506);
t_508 = a0.f_1.clone();
t_509 = Tstd_Tuple2_4275d891 { f_0: t_507, f_1: t_508 };
r_567 = (&*(slf))(t_509);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_510 = __f0.clone();
v_511 = __f1.clone();
v_512 = __f2.clone();
v_513 = __f3.clone();
t_514 = a0.f_0.clone();
t_515 = Big::S(1i64);
t_516 = __nm_badd(t_514, t_515);
t_517 = a0.f_1.clone();
t_518 = Tstd_Tuple2_4275d891 { f_0: t_516, f_1: t_517 };
r_567 = (&*(slf))(t_518);
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_519 = __f0.clone();
v_520 = __f1.clone();
v_521 = __f2.clone();
v_522 = __f3.clone();
v_523 = __f4.clone();
v_524 = __f5.clone();
t_525 = a0.f_0.clone();
t_526 = Big::S(1i64);
t_527 = __nm_badd(t_525, t_526);
t_528 = a0.f_1.clone();
t_529 = Tstd_Tuple2_4275d891 { f_0: t_527, f_1: t_528 };
r_567 = (&*(slf))(t_529);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_530 = __f0.clone();
v_531 = __f1.clone();
t_532 = a0.f_0.clone();
t_533 = Big::S(1i64);
t_534 = __nm_badd(t_532, t_533);
t_535 = a0.f_1.clone();
t_536 = Tstd_Tuple2_4275d891 { f_0: t_534, f_1: t_535 };
r_567 = (&*(slf))(t_536);
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_537 = __f0.clone();
t_538 = a0.f_0.clone();
t_539 = Big::S(1i64);
t_540 = __nm_badd(t_538, t_539);
t_541 = a0.f_1.clone();
t_542 = Tstd_Tuple2_4275d891 { f_0: t_540, f_1: t_541 };
r_567 = (&*(slf))(t_542);
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_543 = __f0.clone();
t_544 = a0.f_0.clone();
t_545 = Big::S(1i64);
t_546 = __nm_badd(t_544, t_545);
t_547 = a0.f_1.clone();
t_548 = Tstd_Tuple2_4275d891 { f_0: t_546, f_1: t_547 };
r_567 = (&*(slf))(t_548);
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_549 = __f0.clone();
t_550 = a0.f_0.clone();
t_551 = Big::S(1i64);
t_552 = __nm_badd(t_550, t_551);
t_553 = a0.f_1.clone();
t_554 = Tstd_Tuple2_4275d891 { f_0: t_552, f_1: t_553 };
r_567 = (&*(slf))(t_554);
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_555 = __f0.clone();
t_556 = a0.f_0.clone();
t_557 = Big::S(1i64);
t_558 = __nm_badd(t_556, t_557);
t_559 = a0.f_1.clone();
t_560 = Tstd_Tuple2_4275d891 { f_0: t_558, f_1: t_559 };
r_567 = (&*(slf))(t_560);
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_561 = __f0.clone();
t_562 = a0.f_0.clone();
t_563 = Big::S(1i64);
t_564 = __nm_badd(t_562, t_563);
t_565 = a0.f_1.clone();
t_566 = Tstd_Tuple2_4275d891 { f_0: t_564, f_1: t_565 };
r_567 = (&*(slf))(t_566);
}
_ => {
__nm_trap();
}
}
}
r_568 = r_567;
}
return r_568;
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_579(mut cp_580: Arc<Vec<Tstrata_types_ObjectTypeId>>, mut cp_591: Tstrata_types_TenantSchema, mut cp_602: Tstrata_types_TenantSchema, mut cp_605: Tstrata_kernel_rules_Lookup, mut cp_740: Arc<Vec<Tstrata_types_SchemaChange>>, mut cp_741: Tstrata_types_Timestamp, mut cp_742: Tstd_Map_df6a16c2, mut a0: Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a {
let mut t_581: Big = Big::default();
let mut t_582: Big = Big::default();
let mut t_583: u8 = 0u8;
let mut t_584: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_585: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_586: Tstd_Tuple2_8f05bd60 = Tstd_Tuple2_8f05bd60::__nm_zero();
let mut t_587: Big = Big::default();
let mut t_588: Big = Big::default();
let mut x_589: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_590: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_592: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_593: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_594: Big = Big::default();
let mut t_595: Big = Big::default();
let mut t_596: Big = Big::default();
let mut t_597: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_598: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_599: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_600: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_601: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_603: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_604: u8 = 0u8;
let mut t_606: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_607: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_743: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
let mut t_744: Big = Big::default();
let mut t_745: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_746: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_747: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_748: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_749: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut t_750: Big = Big::default();
let mut t_751: Big = Big::default();
let mut t_752: Big = Big::default();
let mut t_753: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_754: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_755: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut r_756: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_757: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_758: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut slf: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
slf = { let __c0 = cp_580.clone(); let __c1 = cp_591.clone(); let __c2 = cp_602.clone(); let __c3 = cp_605.clone(); let __c4 = cp_740.clone(); let __c5 = cp_741.clone(); let __c6 = cp_742.clone(); (Arc::new(move |_a0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { k_strata_kernel_transition_plan_migration_8c767184_u_l_579(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>) };
t_581 = __nm_bofu((((cp_580.len() as u64)) as u128));
t_582 = a0.f_0.clone();
t_583 = __nm_ble(t_581, t_582);
if (t_583) != 0 {
t_584 = a0.f_1.clone();
t_585 = a0.f_2.clone();
t_586 = Tstd_Tuple2_8f05bd60 { f_0: t_584, f_1: t_585 };
r_758 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C0(t_586)) };
} else {
t_587 = a0.f_0.clone();
t_588 = __nm_bofu((((cp_580.len() as u64)) as u128));
if (((__nm_blt(t_587.clone(), Big::S(0i64))) | (__nm_ble(t_588, t_587.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_589 = cp_580[__nm_ix(((__nm_btos(t_587)) as u64))].clone();
t_590 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_592 = cp_591.f_1.clone();
t_593 = k_std_map_get_72d7be2b_u(t_590, t_592, x_589.clone());
{ let __nm_s = t_593;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_594 = a0.f_0.clone();
t_595 = Big::S(1i64);
t_596 = __nm_badd(t_594, t_595);
t_597 = a0.f_1.clone();
t_598 = a0.f_2.clone();
t_599 = Tstd_Tuple3_9e400f66 { f_0: t_596, f_1: t_597, f_2: t_598 };
r_757 = (&*(slf))(t_599);
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_600 = __f0.clone();
t_601 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_603 = cp_602.f_1.clone();
t_604 = k_std_map_has_603daa88_u(t_601, t_603, x_589.clone());
if (t_604) != 0 {
t_606 = k_strata_kernel_rules_Lookup_all_of_217610a1_u(cp_605.clone(), x_589.clone());
{ let __nm_s = t_606;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_607 = __f0.clone();
t_743 = { let __c0 = v_607; let __c1 = slf; let __c2 = a0.f_0.clone(); let __c3 = cp_740; let __c4 = x_589; let __c5 = cp_741; let __c6 = cp_742; let __c7 = v_600; let __c8 = cp_605; let __c9 = cp_591; (Arc::new(move |_a0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { k_strata_kernel_transition_plan_migration_8c767184_u_l_608(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), __c7.clone(), __c8.clone(), __c9.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>) };
t_744 = Big::S(0i64);
t_745 = a0.f_1.clone();
t_746 = a0.f_2.clone();
t_747 = Tstd_Tuple3_9e400f66 { f_0: t_744, f_1: t_745, f_2: t_746 };
r_749 = (&*(t_743))(t_747);
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_748 = __f0.clone();
r_749 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_748)) };
}
_ => {
__nm_trap();
}
}
}
r_756 = r_749;
} else {
t_750 = a0.f_0.clone();
t_751 = Big::S(1i64);
t_752 = __nm_badd(t_750, t_751);
t_753 = a0.f_1.clone();
t_754 = a0.f_2.clone();
t_755 = Tstd_Tuple3_9e400f66 { f_0: t_752, f_1: t_753, f_2: t_754 };
r_756 = (&*(slf))(t_755);
}
r_757 = r_756;
}
_ => {
__nm_trap();
}
}
}
r_758 = r_757;
}
return r_758;
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_608(mut cp_609: Arc<Vec<Tstrata_types_Record>>, mut cp_613: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>, mut cp_614: Big, mut cp_626: Arc<Vec<Tstrata_types_SchemaChange>>, mut cp_627: Tstrata_types_ObjectTypeId, mut cp_628: Tstrata_types_Timestamp, mut cp_635: Tstd_Map_df6a16c2, mut cp_658: Tstrata_types_ObjectTypeDef, mut cp_685: Tstrata_kernel_rules_Lookup, mut cp_711: Tstrata_types_TenantSchema, mut a0: Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a {
let mut t_610: Big = Big::default();
let mut t_611: Big = Big::default();
let mut t_612: u8 = 0u8;
let mut t_615: Big = Big::default();
let mut t_616: Big = Big::default();
let mut t_617: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_618: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_619: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut t_620: Big = Big::default();
let mut t_621: Big = Big::default();
let mut x_622: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_623: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_624: u64 = 0u64;
let mut x_625: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_629: Tstrata_types_Result_8ff63fca = Tstrata_types_Result_8ff63fca::__nm_zero();
let mut v_630: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_631: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_632: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_633: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_634: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_636: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_637: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut v_638: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_639: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_640: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_641: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_642: u64 = 0u64;
let mut t_643: u64 = 0u64;
let mut t_645: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_646: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_647: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_648: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_649: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_650: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_651: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_652: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_653: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_654: u64 = 0u64;
let mut t_655: u64 = 0u64;
let mut t_657: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_659: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_660: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_661: u8 = 0u8;
let mut t_662: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_663: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_664: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_665: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_666: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_667: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_668: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_669: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_670: u8 = 0u8;
let mut x_671: u8 = 0u8;
let mut t_672: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_673: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_674: u8 = 0u8;
let mut t_675: u64 = 0u64;
let mut r_676: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_677: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_678: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>);
let mut t_679: Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>> = (Arc::new(|_p0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>);
let mut t_680: u8 = 0u8;
let mut t_681: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_682: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_683: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut x_684: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_686: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_687: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_688: Tstrata_types_Result_9baf6166 = Tstrata_types_Result_9baf6166::__nm_zero();
let mut v_689: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_695: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_696: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut x_697: u8 = 0u8;
let mut t_698: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_699: u64 = 0u64;
let mut r_700: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_701: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_702: Big = Big::default();
let mut t_703: Big = Big::default();
let mut t_704: Big = Big::default();
let mut t_705: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut t_706: Big = Big::default();
let mut t_707: Tstd_Tuple2_2095af4f = Tstd_Tuple2_2095af4f::__nm_zero();
let mut r_708: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut r_709: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut x_710: Arc<Vec<Tstd_Tuple2_2095af4f>> = Arc::new(Vec::new());
let mut t_712: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_713: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_714: Tstrata_types_Result_bdeb424f = Tstrata_types_Result_bdeb424f::__nm_zero();
let mut v_715: Tstrata_kernel_rules_Validation = Tstrata_kernel_rules_Validation::__nm_zero();
let mut t_716: Arc<Vec<Tstrata_kernel_rules_Failure>> = Arc::new(Vec::new());
let mut t_717: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_718: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_719: Tstrata_kernel_rules_Failure = Tstrata_kernel_rules_Failure::__nm_zero();
let mut t_720: u64 = 0u64;
let mut t_721: u64 = 0u64;
let mut t_723: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_724: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_725: Tstrata_kernel_transition_Violation = Tstrata_kernel_transition_Violation::__nm_zero();
let mut x_726: Arc<Vec<Tstrata_kernel_transition_Violation>> = Arc::new(Vec::new());
let mut t_727: Big = Big::default();
let mut t_728: Big = Big::default();
let mut t_729: Big = Big::default();
let mut t_730: Tstd_Tuple3_9e400f66 = Tstd_Tuple3_9e400f66::__nm_zero();
let mut v_731: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_732: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_733: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_734: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut v_735: Arc<str> = Arc::<str>::from("");
let mut t_736: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_737: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_738: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut r_739: Tstrata_types_Result_54386b6a = Tstrata_types_Result_54386b6a::__nm_zero();
let mut slf: Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a> = (Arc::new(|_p0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>);
slf = { let __c0 = cp_609.clone(); let __c1 = cp_613.clone(); let __c2 = cp_614.clone(); let __c3 = cp_626.clone(); let __c4 = cp_627.clone(); let __c5 = cp_628.clone(); let __c6 = cp_635.clone(); let __c7 = cp_658.clone(); let __c8 = cp_685.clone(); let __c9 = cp_711.clone(); (Arc::new(move |_a0: Tstd_Tuple3_9e400f66| -> Tstrata_types_Result_54386b6a { k_strata_kernel_transition_plan_migration_8c767184_u_l_608(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), __c7.clone(), __c8.clone(), __c9.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple3_9e400f66) -> Tstrata_types_Result_54386b6a>) };
t_610 = __nm_bofu((((cp_609.len() as u64)) as u128));
t_611 = a0.f_0.clone();
t_612 = __nm_ble(t_610, t_611);
if (t_612) != 0 {
t_615 = Big::S(1i64);
t_616 = __nm_badd(cp_614, t_615);
t_617 = a0.f_1.clone();
t_618 = a0.f_2.clone();
t_619 = Tstd_Tuple3_9e400f66 { f_0: t_616, f_1: t_617, f_2: t_618 };
r_739 = (&*(cp_613))(t_619);
} else {
t_620 = a0.f_0.clone();
t_621 = __nm_bofu((((cp_609.len() as u64)) as u128));
if (((__nm_blt(t_620.clone(), Big::S(0i64))) | (__nm_ble(t_621, t_620.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_622 = cp_609[__nm_ix(((__nm_btos(t_620)) as u64))].clone();
x_623 = x_622.f_0.clone();
x_624 = x_622.f_2.clone();
x_625 = x_622.f_6.clone();
t_629 = k_strata_kernel_rewrite_carry_fields_53719a60_u(cp_626, cp_627.clone(), x_625.clone(), cp_628.clone());
{ let __nm_s = t_629;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8ff63fca::C0(__f0) => {
v_630 = __f0.clone();
t_631 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_632 = k_std_Tuple2_cmp_5f72b2af(t_631);
t_633 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_634 = (&*(t_632))(t_633);
t_636 = Tstd_Tuple2_da862ef4 { f_0: cp_627.clone(), f_1: x_623.clone() };
t_637 = k_std_map_get_d6db1857_u(t_634, cp_635, t_636);
{ let __nm_s = t_637;
match &*__nm_s.v {
__nm_Tstd_Option_d7450b5e::C0 => {
r_648 = v_630;
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_638 = __f0.clone();
t_639 = k_std_map_entries_53c3aff2(v_638);
t_640 = v_630;
t_642 = 0u64;
t_643 = (t_639.len() as u64);
'l_L_644: loop {
__nm_tick("strata.kernel.transition.plan_migration");
if ((((t_642) >= (t_643)) as u8)) != 0 {
break 'l_L_644;
} else {
}
t_641 = t_639[__nm_ix(t_642)].clone();
t_645 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_646 = t_641.f_0.clone();
t_647 = t_641.f_1.clone();
t_640 = k_std_map_insert_a112722b_u(t_645, t_640, t_646, t_647);
t_642 = (t_642).wrapping_add(1u64);
}
r_648 = t_640;
}
_ => {
__nm_trap();
}
}
}
x_649 = r_648;
t_650 = k_std_map_entries_53c3aff2(x_649);
t_651 = k_std_map_empty_4af37d18();
t_652 = t_651;
t_654 = 0u64;
t_655 = (t_650.len() as u64);
'l_L_656: loop {
__nm_tick("strata.kernel.transition.plan_migration");
if ((((t_654) >= (t_655)) as u8)) != 0 {
break 'l_L_656;
} else {
}
t_653 = t_650[__nm_ix(t_654)].clone();
t_657 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_659 = cp_658.f_2.clone();
t_660 = t_653.f_0.clone();
t_661 = k_std_map_has_e02d1ba1_u(t_657, t_659, t_660);
if (t_661) != 0 {
t_662 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_663 = t_653.f_0.clone();
t_664 = t_653.f_1.clone();
r_665 = k_std_map_insert_a112722b_u(t_662, t_652, t_663, t_664);
} else {
r_665 = t_652;
}
t_652 = r_665;
t_654 = (t_654).wrapping_add(1u64);
}
x_666 = t_652;
x_667 = k_strata_kernel_normalise_normalise_fields_03311fbe_u(cp_658.clone(), x_666);
t_668 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_669 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_670 = k_std_Map_eq_827d1900_u(t_668, t_669, x_667.clone(), x_625.clone());
x_671 = ((t_670) ^ (1u8));
t_672 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_673 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_674 = k_std_Map_eq_827d1900_u(t_672, t_673, x_667.clone(), x_625.clone());
if (t_674) != 0 {
r_676 = x_622.clone();
} else {
t_675 = (x_624).wrapping_add(1u64);
r_676 = Tstrata_types_Record { f_2: t_675, f_5: cp_628.clone(), f_6: x_667.clone(), ..x_622.clone() };
}
x_677 = r_676;
t_678 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8> { k_strata_types_FieldId_eq_929a38f5(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> u8>>) };
t_679 = { (Arc::new(move |_a0: Tstrata_types_Value| -> Arc<dyn Fn(Tstrata_types_Value) -> u8> { k_strata_types_Value_eq_f48447d0(_a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Arc<dyn Fn(Tstrata_types_Value) -> u8>>) };
t_680 = k_std_Map_eq_827d1900_u(t_678, t_679, x_667, x_625);
if (t_680) != 0 {
r_683 = a0.f_1.clone();
} else {
t_681 = a0.f_1.clone();
t_682 = Tstd_Tuple2_2095af4f { f_0: x_622.clone(), f_1: x_677.clone() };
r_683 = { let mut __t = t_681; let __v = t_682; __nm_push("strata.kernel.transition.plan_migration", &mut __t, __v); __t };
}
x_684 = r_683;
t_686 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_687 = k_std_set_empty_1c7e9b02();
t_688 = k_strata_kernel_computed_values_d7eb0ede_u(cp_685.clone(), cp_658.clone(), x_677.clone(), t_686, t_687, cp_628.clone());
{ let __nm_s = t_688;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9baf6166::C0(__f0) => {
v_689 = __f0.clone();
t_695 = { let __c0 = x_677.clone(); (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_kernel_transition_plan_migration_8c767184_u_l_690(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_696 = k_std_map_entries_53c3aff2(v_689.clone());
x_697 = k_std_array_all_ed145705_u(t_695, t_696);
if (x_697) != 0 {
r_700 = x_677;
} else {
t_698 = k_strata_kernel_computed_store_9b29c6db_u(x_677, v_689);
t_699 = (x_624).wrapping_add(1u64);
r_700 = Tstrata_types_Record { f_2: t_699, f_5: cp_628.clone(), ..t_698 };
}
x_701 = r_700;
if (x_697) != 0 {
r_709 = x_684;
} else {
if (x_671) != 0 {
t_702 = __nm_bofu((((x_684.len() as u64)) as u128));
t_703 = Big::S(1i64);
t_704 = __nm_bsub(t_702, t_703);
t_705 = Tstd_Tuple2_2095af4f { f_0: x_622, f_1: x_701.clone() };
t_706 = __nm_bofu((((x_684.len() as u64)) as u128));
if (((__nm_blt(t_704.clone(), Big::S(0i64))) | (__nm_ble(t_706, t_704.clone())))) != 0 {
__nm_fail("strata.kernel.transition.plan_migration", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_708 = { let mut __t = x_684; let __i = __nm_ix(((__nm_btos(t_704)) as u64)); let __v = t_705; __nm_set("strata.kernel.transition.plan_migration", &mut __t, __i, __v); __t };
} else {
t_707 = Tstd_Tuple2_2095af4f { f_0: x_622, f_1: x_701.clone() };
r_708 = { let mut __t = x_684; let __v = t_707; __nm_push("strata.kernel.transition.plan_migration", &mut __t, __v); __t };
}
r_709 = r_708;
}
x_710 = r_709;
t_712 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_713 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) };
t_714 = k_strata_kernel_rules_validate_record_0aafab07_u(cp_685, cp_711, cp_658, x_701, t_712, t_713, cp_628);
{ let __nm_s = t_714;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bdeb424f::C0(__f0) => {
v_715 = __f0.clone();
t_716 = v_715.f_1.clone();
t_717 = a0.f_2.clone();
t_718 = t_717;
t_720 = 0u64;
t_721 = (t_716.len() as u64);
'l_L_722: loop {
__nm_tick("strata.kernel.transition.plan_migration");
if ((((t_720) >= (t_721)) as u8)) != 0 {
break 'l_L_722;
} else {
}
t_719 = t_716[__nm_ix(t_720)].clone();
t_723 = t_719.f_0.clone();
t_724 = t_719.f_1.clone();
t_725 = Tstrata_kernel_transition_Violation { f_0: cp_627.clone(), f_1: x_623.clone(), f_2: t_723, f_3: t_724 };
{ let __v = t_725; __nm_push("strata.kernel.transition.plan_migration", &mut t_718, __v); }
t_720 = (t_720).wrapping_add(1u64);
}
x_726 = t_718;
t_727 = a0.f_0.clone();
t_728 = Big::S(1i64);
t_729 = __nm_badd(t_727, t_728);
t_730 = Tstd_Tuple3_9e400f66 { f_0: t_729, f_1: x_710, f_2: x_726 };
r_732 = (&*(slf))(t_730);
}
__nm_Tstrata_types_Result_bdeb424f::C1(__f0) => {
v_731 = __f0.clone();
r_732 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_731)) };
}
_ => {
__nm_trap();
}
}
}
r_734 = r_732;
}
__nm_Tstrata_types_Result_9baf6166::C1(__f0) => {
v_733 = __f0.clone();
r_734 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(v_733)) };
}
_ => {
__nm_trap();
}
}
}
r_738 = r_734;
}
__nm_Tstrata_types_Result_8ff63fca::C1(__f0) => {
v_735 = __f0.clone();
t_736 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C19) };
t_737 = k_strata_kernel_intent_DomainError_new_996df661_u(t_736, v_735);
r_738 = Tstrata_types_Result_54386b6a { v: Arc::new(__nm_Tstrata_types_Result_54386b6a::C1(t_737)) };
}
_ => {
__nm_trap();
}
}
}
r_739 = r_738;
}
return r_739;
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_690(mut cp_691: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_692: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_693: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_694: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_692 = a0.f_0.clone();
t_693 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_691, t_692);
t_694 = a0.f_1.clone();
return k_strata_types_Value_eq_f48447d0_u(t_693, t_694);
}

pub fn k_strata_kernel_transition_plan_migration_8c767184_u_l_782(mut a0: Arc<str>) -> Tstrata_types_Check {
return k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("schema:consistency"), a0);
}

