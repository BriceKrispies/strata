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
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;
use nmv_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_af2ab5ca {
C0,
C1(Tstrata_kernel_rules_Lookup),
}
#[derive(Clone)]
pub struct Tstd_Option_af2ab5ca { pub v: Arc<__nm_Tstd_Option_af2ab5ca> }

impl Tstd_Option_af2ab5ca {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_be7687be {
C0,
C1(Tstrata_kernel_expr_Row),
}
#[derive(Clone)]
pub struct Tstd_Option_be7687be { pub v: Arc<__nm_Tstd_Option_be7687be> }

impl Tstd_Option_be7687be {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_definitions_ReferenceCheck {
C0(Tstd_Option_ac72a09a),
C1,
}
#[derive(Clone)]
pub struct Tstrata_kernel_definitions_ReferenceCheck { pub v: Arc<__nm_Tstrata_kernel_definitions_ReferenceCheck> }

impl Tstrata_kernel_definitions_ReferenceCheck {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_definitions_StepCheck {
pub f_0: Tstrata_types_TenantSchema,
pub f_1: Tstd_Set_a4e5261e,
pub f_2: Tstd_Map_32c06dab,
pub f_3: Arc<str>,
pub f_4: Tstd_Set_284063f7,
}

impl Tstrata_kernel_definitions_StepCheck {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_definitions_StepCheck { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Arc::<str>::from(""), f_4: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_duties_Separation {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Arc<str>,
pub f_3: Arc<str>,
pub f_4: Arc<str>,
}

impl Tstrata_kernel_duties_Separation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_duties_Separation { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Arc::<str>::from(""), f_3: Arc::<str>::from(""), f_4: Arc::<str>::from("") } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_Env {
pub f_0: Tstd_Option_f8e46209,
pub f_1: Tstd_Option_f8e46209,
pub f_2: Tstd_Option_f8e46209,
pub f_3: Tstd_Map_7ba94ddd,
pub f_4: Tstrata_types_Timestamp,
pub f_5: Tstrata_types_Principal,
pub f_6: Tstd_Set_a4e5261e,
pub f_7: Tstd_Option_af2ab5ca,
}

impl Tstrata_kernel_expr_Env {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Env { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_2: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_6: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_Row {
pub f_0: Tstrata_types_Record,
}

impl Tstrata_kernel_expr_Row {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Row { f_0: Tstrata_types_Record { f_0: Tstrata_types_RecordId { f_0: 0u64 }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u64, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: Tstd_Map_53439446 { f_0: Arc::new(Vec::new()) } } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_Scopes {
pub f_0: Tstrata_kernel_expr_Env,
pub f_1: Tstd_Option_be7687be,
pub f_2: Tstd_Option_be7687be,
pub f_3: Tstd_Option_be7687be,
}

impl Tstrata_kernel_expr_Scopes {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_Scopes { f_0: Tstrata_kernel_expr_Env { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_2: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_3: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_6: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) } }, f_1: Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) }, f_2: Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) }, f_3: Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_expr_TypeEnv {
pub f_0: Tstd_Map_32c06dab,
pub f_1: Tstd_Set_284063f7,
pub f_2: Tstd_Set_a4e5261e,
pub f_3: Tstd_Map_8000f1a8,
}

impl Tstrata_kernel_expr_TypeEnv {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_expr_TypeEnv { f_0: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstrata_kernel_rules_Lookup {
pub f_0: Tstrata_types_TenantState,
pub f_1: Tstrata_types_Coverage,
}

impl Tstrata_kernel_rules_Lookup {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_rules_Subject {
pub f_0: Tstd_Option_f8e46209,
pub f_1: Tstd_Option_f8e46209,
}

impl Tstrata_kernel_rules_Subject {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Subject { f_0: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) }, f_1: Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) } } }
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

pub fn k_std_array_any_59c014e0_u(mut a0: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_duties_Separation>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_duties_Separation = Tstrata_kernel_duties_Separation::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut r_5: u8 = 0u8;
t_0 = 0u8;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.any");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
if (t_0) != 0 {
r_5 = 1u8;
} else {
r_5 = (&*(a0.clone()))(t_1);
}
t_0 = r_5;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_computed_fits_83818c92_u(mut a0: Tstrata_types_Shape, mut a1: Tstrata_types_FieldType) -> u8 {
let mut t_0: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_1: u8 = 0u8;
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_4: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_6: u64 = 0u64;
let mut v_7: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_8: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_9: u8 = 0u8;
t_0 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
t_1 = k_strata_types_Shape_eq_003b5d33_u(a0.clone(), t_0);
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_8 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
__nm_Tstrata_types_FieldType::C1 => {
r_8 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
}
__nm_Tstrata_types_FieldType::C2 => {
r_8 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}
__nm_Tstrata_types_FieldType::C3 => {
r_8 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_8 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_4 = __f0.clone();
r_8 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
r_8 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_8 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
_ => {
__nm_trap();
}
}
}
t_9 = k_strata_types_Shape_eq_003b5d33_u(a0, r_8);
return ((t_1) | (t_9));
}

pub fn k_strata_kernel_computed_nodes_bcc8bc0d(mut a0: Tstrata_types_Expr) -> Arc<Vec<Tstrata_types_Expr>> {
let mut t_0: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_operations_children_211c9cc2(a0.clone());
t_1 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_2 = { let mut __t = t_1; let __v = a0; __nm_push("strata.kernel.computed.nodes", &mut __t, __v); __t };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.computed.nodes");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_computed_nodes_bcc8bc0d(t_4);
t_3 = k_std_array_concat_19007941_u(t_3, t_8);
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_computed_problems_7588fade_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstd_Set_a4e5261e, mut a3: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_11: u8 = 0u8;
let mut t_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut r_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_42: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_43: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_44: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_45: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_46: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_47: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_48: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_49: u8 = 0u8;
let mut t_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut r_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut r_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_72: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut v_78: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_79: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_80: Arc<str> = Arc::<str>::from("");
let mut r_81: u8 = 0u8;
let mut t_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut r_89: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_91: u8 = 0u8;
let mut t_92: u8 = 0u8;
let mut t_93: u8 = 0u8;
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut r_103: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_106: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_107: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_108: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_109: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_110: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_111: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_112: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_114: u8 = 0u8;
let mut r_115: u8 = 0u8;
let mut t_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut r_125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_127: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_128: Arc<str> = Arc::<str>::from("");
let mut v_129: Arc<str> = Arc::<str>::from("");
let mut r_130: u8 = 0u8;
let mut t_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut r_138: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_139: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_140: Big = Big::default();
let mut t_141: Big = Big::default();
let mut t_142: u8 = 0u8;
let mut t_143: Big = Big::default();
let mut t_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: u64 = 0u64;
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Arc<str> = Arc::<str>::from("");
let mut t_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut r_161: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_162: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_163: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_164: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_165: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_166: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_167: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_168: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_169: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_170: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_171: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_172: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_173: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_174: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_175: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_176: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut r_177: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_178: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_179: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_180: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_181: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_182: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_183: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_184: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_185: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_186: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_187: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_188: u8 = 0u8;
let mut r_189: u8 = 0u8;
let mut r_190: u8 = 0u8;
let mut t_191: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Arc<str> = Arc::<str>::from("");
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut r_202: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_203: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_204: Arc<str> = Arc::<str>::from("");
let mut t_205: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut t_214: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut v_221: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_222: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut v_229: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_230: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_231: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_232: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_233: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_234: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_235: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_236: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_237: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_238: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_239: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_240: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_241: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_242: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_243: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_244: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_245: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_246: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_247: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_248: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_249: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_250: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_251: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_252: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_253: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_254: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_255: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_256: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_257: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_258: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_259: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_260: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_261: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_262: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_263: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_264: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_265: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_266: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a1.f_2.clone();
t_1 = k_std_map_values_e3472a93(t_0);
t_2 = a3;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.computed.problems");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = t_3.f_9.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_266 = t_2;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_8 = __f0.clone();
t_9 = t_3.f_5.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_10 = __f0.clone();
r_11 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_11) != 0 {
t_12 = a1.f_0.clone();
t_13 = t_12.f_0.clone();
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(".")));
t_15 = t_3.f_0.clone();
t_16 = t_15.f_0.clone();
t_17 = __nm_cat(&*(t_14), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(": a computed field declares no default (D-8307)")));
r_19 = { let mut __t = t_2; let __v = t_18; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_19 = t_2;
}
x_20 = r_19;
t_21 = t_3.f_4.clone();
if (t_21) != 0 {
t_22 = a1.f_0.clone();
t_23 = t_22.f_0.clone();
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(".")));
t_25 = t_3.f_0.clone();
t_26 = t_25.f_0.clone();
t_27 = __nm_cat(&*(t_24), &*(t_26));
t_28 = __nm_cat(&*(t_27), &*(Arc::<str>::from(": a computed field cannot be unique (D-8307)")));
r_29 = { let mut __t = x_20; let __v = t_28; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_29 = x_20;
}
x_30 = r_29;
t_31 = t_3.f_3.clone();
if (t_31) != 0 {
t_32 = a1.f_0.clone();
t_33 = t_32.f_0.clone();
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(".")));
t_35 = t_3.f_0.clone();
t_36 = t_35.f_0.clone();
t_37 = __nm_cat(&*(t_34), &*(t_36));
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from(": a computed field cannot be required (D-8307)")));
r_39 = { let mut __t = x_30; let __v = t_38; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_39 = x_30;
}
x_40 = r_39;
t_41 = a1.f_2.clone();
t_42 = k_std_set_empty_f00da84b();
t_43 = a0.f_1.clone();
t_44 = Tstrata_kernel_expr_TypeEnv { f_0: t_41, f_1: t_42, f_2: a2.clone(), f_3: t_43 };
t_45 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(t_44);
t_46 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_8.clone(), t_45);
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_47 = __f0.clone();
t_48 = t_3.f_2.clone();
t_49 = k_strata_kernel_computed_fits_83818c92_u(v_47.clone(), t_48);
if (t_49) != 0 {
r_60 = x_40;
} else {
t_50 = a1.f_0.clone();
t_51 = t_50.f_0.clone();
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from(".")));
t_53 = t_3.f_0.clone();
t_54 = t_53.f_0.clone();
t_55 = __nm_cat(&*(t_52), &*(t_54));
t_56 = __nm_cat(&*(t_55), &*(Arc::<str>::from(": computed is ")));
t_57 = k_strata_kernel_debug_types_Shape_d236c0b5(v_47);
t_58 = __nm_cat(&*(t_56), &*(t_57));
t_59 = __nm_cat(&*(t_58), &*(Arc::<str>::from(", which the type of the field does not hold")));
r_60 = { let mut __t = x_40; let __v = t_59; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
r_70 = r_60;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_61 = __f0.clone();
t_62 = a1.f_0.clone();
t_63 = t_62.f_0.clone();
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(".")));
t_65 = t_3.f_0.clone();
t_66 = t_65.f_0.clone();
t_67 = __nm_cat(&*(t_64), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(": computed: ")));
t_69 = __nm_cat(&*(t_68), &*(v_61));
r_70 = { let mut __t = x_40; let __v = t_69; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = k_strata_kernel_computed_nodes_bcc8bc0d(v_8);
t_73 = x_71;
t_75 = 0u64;
t_76 = (t_72.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.computed.problems");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = t_72[__nm_ix(t_75)].clone();
{ let __nm_s = t_74;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_78 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
{ let __nm_s = v_79;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_81 = 0u8;
}
__nm_Tstrata_types_Scope::C1 => {
r_81 = 1u8;
}
__nm_Tstrata_types_Scope::C2 => {
r_81 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_81) != 0 {
t_82 = a1.f_0.clone();
t_83 = t_82.f_0.clone();
t_84 = __nm_cat(&*(t_83), &*(Arc::<str>::from(".")));
t_85 = t_3.f_0.clone();
t_86 = t_85.f_0.clone();
t_87 = __nm_cat(&*(t_84), &*(t_86));
t_88 = __nm_cat(&*(t_87), &*(Arc::<str>::from(": computed reads the old or new record, which a recomputation does not have")));
r_89 = { let mut __t = t_73; let __v = t_88; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_89 = t_73;
}
x_90 = r_89;
t_91 = __nm_seq(&*(v_80.clone()), &*(Arc::<str>::from("$version")));
t_92 = __nm_seq(&*(v_80.clone()), &*(Arc::<str>::from("$updated_at")));
t_93 = ((t_91) | (t_92));
if (t_93) != 0 {
t_94 = a1.f_0.clone();
t_95 = t_94.f_0.clone();
t_96 = __nm_cat(&*(t_95), &*(Arc::<str>::from(".")));
t_97 = t_3.f_0.clone();
t_98 = t_97.f_0.clone();
t_99 = __nm_cat(&*(t_96), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(": computed reads ")));
t_101 = __nm_cat(&*(t_100), &*(v_80.clone()));
t_102 = __nm_cat(&*(t_101), &*(Arc::<str>::from(", which its own recomputation changes (D-8307)")));
r_103 = { let mut __t = x_90; let __v = t_102; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_103 = x_90;
}
x_104 = r_103;
t_105 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_80.clone());
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_106 = __f0.clone();
t_107 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_108 = a1.f_2.clone();
r_110 = k_std_map_get_57f6cd71_u(t_107, t_108, v_106);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_109 = __f0.clone();
r_110 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_110;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_115 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_111 = __f0.clone();
t_112 = v_111.f_9.clone();
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_114 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_113 = __f0.clone();
r_114 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_115 = r_114;
}
_ => {
__nm_trap();
}
}
}
if (r_115) != 0 {
t_116 = a1.f_0.clone();
t_117 = t_116.f_0.clone();
t_118 = __nm_cat(&*(t_117), &*(Arc::<str>::from(".")));
t_119 = t_3.f_0.clone();
t_120 = t_119.f_0.clone();
t_121 = __nm_cat(&*(t_118), &*(t_120));
t_122 = __nm_cat(&*(t_121), &*(Arc::<str>::from(": computed reads computed field ")));
t_123 = __nm_cat(&*(t_122), &*(v_80));
t_124 = __nm_cat(&*(t_123), &*(Arc::<str>::from("; a computed field reads stored fields only (D-8307)")));
r_125 = { let mut __t = x_104; let __v = t_124; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_125 = x_104;
}
x_126 = r_125;
r_264 = x_126;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
v_129 = __f2.clone();
{ let __nm_s = v_127;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_130 = 0u8;
}
__nm_Tstrata_types_Scope::C1 => {
r_130 = 1u8;
}
__nm_Tstrata_types_Scope::C2 => {
r_130 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_130) != 0 {
t_131 = a1.f_0.clone();
t_132 = t_131.f_0.clone();
t_133 = __nm_cat(&*(t_132), &*(Arc::<str>::from(".")));
t_134 = t_3.f_0.clone();
t_135 = t_134.f_0.clone();
t_136 = __nm_cat(&*(t_133), &*(t_135));
t_137 = __nm_cat(&*(t_136), &*(Arc::<str>::from(": computed follows a reference of the old or new record, which a recomputation does not have")));
r_138 = { let mut __t = t_73; let __v = t_137; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_138 = t_73;
}
x_139 = r_138;
t_140 = Big::S(0i64);
t_141 = __nm_bofu(((__nm_sblen(&*(v_129.clone()))) as u128));
t_142 = __nm_blt(t_140, t_141);
t_143 = Big::S(0i64);
t_144 = Big::S(1i64);
t_145 = __nm_bofu(((__nm_sblen(&*(v_129.clone()))) as u128));
if (((__nm_blt(t_143.clone(), Big::S(0i64))) | (((__nm_blt(t_144.clone(), Big::S(0i64))) | (((__nm_blt(t_145.clone(), t_143.clone())) | (__nm_blt(__nm_bsub(t_145.clone(), t_143.clone()), t_144.clone())))))))) != 0 {
__nm_fail("strata.kernel.computed.problems", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_146 = (((__nm_btos(t_143.clone())) as u64)).wrapping_add(((__nm_btos(t_144.clone())) as u64));
if ((((((__nm_sbound(&*(v_129.clone()), ((__nm_btos(t_143.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(v_129.clone()), t_146)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.computed.problems", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_147 = __nm_sslice(&*(v_129.clone()), ((__nm_btos(t_143)) as u64), ((__nm_btos(t_144)) as u64));
t_148 = __nm_seq(&*(t_147), &*(Arc::<str>::from("$")));
t_149 = ((t_142) & (t_148));
if (t_149) != 0 {
t_150 = a1.f_0.clone();
t_151 = t_150.f_0.clone();
t_152 = __nm_cat(&*(t_151), &*(Arc::<str>::from(".")));
t_153 = t_3.f_0.clone();
t_154 = t_153.f_0.clone();
t_155 = __nm_cat(&*(t_152), &*(t_154));
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(": computed follows ")));
t_157 = __nm_cat(&*(t_156), &*(v_128.clone()));
t_158 = __nm_cat(&*(t_157), &*(Arc::<str>::from(" to the system attribute ")));
t_159 = __nm_cat(&*(t_158), &*(v_129.clone()));
t_160 = __nm_cat(&*(t_159), &*(Arc::<str>::from(" (D-8307)")));
r_161 = { let mut __t = x_139; let __v = t_160; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_161 = x_139;
}
x_162 = r_161;
t_163 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_128.clone());
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_164 = __f0.clone();
t_165 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_166 = a1.f_2.clone();
r_168 = k_std_map_get_57f6cd71_u(t_165, t_166, v_164);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_167 = __f0.clone();
r_168 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_168;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_177 = Tstd_Option_c840c1c2 { v: Arc::new(__nm_Tstd_Option_c840c1c2::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_169 = __f0.clone();
t_170 = v_169.f_2.clone();
t_171 = k_strata_kernel_types_FieldType_ref_target_01044950(t_170);
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_176 = Tstd_Option_c840c1c2 { v: Arc::new(__nm_Tstd_Option_c840c1c2::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_172 = __f0.clone();
t_173 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_174 = a0.f_1.clone();
t_175 = v_172.f_0.clone();
r_176 = k_std_map_get_72d7be2b_u(t_173, t_174, t_175);
}
_ => {
__nm_trap();
}
}
}
r_177 = r_176;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_177;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_190 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_178 = __f0.clone();
t_179 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_129.clone());
{ let __nm_s = t_179;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_180 = __f0.clone();
t_181 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_182 = v_178.f_2.clone();
r_184 = k_std_map_get_57f6cd71_u(t_181, t_182, v_180);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_183 = __f0.clone();
r_184 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_184;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_189 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_185 = __f0.clone();
t_186 = v_185.f_9.clone();
{ let __nm_s = t_186;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_188 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_187 = __f0.clone();
r_188 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_189 = r_188;
}
_ => {
__nm_trap();
}
}
}
r_190 = r_189;
}
_ => {
__nm_trap();
}
}
}
if (r_190) != 0 {
t_191 = a1.f_0.clone();
t_192 = t_191.f_0.clone();
t_193 = __nm_cat(&*(t_192), &*(Arc::<str>::from(".")));
t_194 = t_3.f_0.clone();
t_195 = t_194.f_0.clone();
t_196 = __nm_cat(&*(t_193), &*(t_195));
t_197 = __nm_cat(&*(t_196), &*(Arc::<str>::from(": computed follows ")));
t_198 = __nm_cat(&*(t_197), &*(v_128));
t_199 = __nm_cat(&*(t_198), &*(Arc::<str>::from(" to computed field ")));
t_200 = __nm_cat(&*(t_199), &*(v_129));
t_201 = __nm_cat(&*(t_200), &*(Arc::<str>::from("; it reads stored fields only (D-8307)")));
r_202 = { let mut __t = x_162; let __v = t_201; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_202 = x_162;
}
x_203 = r_202;
r_264 = x_203;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_204 = __f0.clone();
t_205 = a1.f_0.clone();
t_206 = t_205.f_0.clone();
t_207 = __nm_cat(&*(t_206), &*(Arc::<str>::from(".")));
t_208 = t_3.f_0.clone();
t_209 = t_208.f_0.clone();
t_210 = __nm_cat(&*(t_207), &*(t_209));
t_211 = __nm_cat(&*(t_210), &*(Arc::<str>::from(": computed reads parameter ")));
t_212 = __nm_cat(&*(t_211), &*(v_204));
t_213 = __nm_cat(&*(t_212), &*(Arc::<str>::from(", which no record supplies (D-8307)")));
r_264 = { let mut __t = t_73; let __v = t_213; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C4 => {
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C5 => {
t_214 = a1.f_0.clone();
t_215 = t_214.f_0.clone();
t_216 = __nm_cat(&*(t_215), &*(Arc::<str>::from(".")));
t_217 = t_3.f_0.clone();
t_218 = t_217.f_0.clone();
t_219 = __nm_cat(&*(t_216), &*(t_218));
t_220 = __nm_cat(&*(t_219), &*(Arc::<str>::from(": computed reads the principal or a role, so one stored value would not be right for every reader (D-8307)")));
r_264 = { let mut __t = t_73; let __v = t_220; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_221 = __f0.clone();
t_222 = a1.f_0.clone();
t_223 = t_222.f_0.clone();
t_224 = __nm_cat(&*(t_223), &*(Arc::<str>::from(".")));
t_225 = t_3.f_0.clone();
t_226 = t_225.f_0.clone();
t_227 = __nm_cat(&*(t_224), &*(t_226));
t_228 = __nm_cat(&*(t_227), &*(Arc::<str>::from(": computed reads the principal or a role, so one stored value would not be right for every reader (D-8307)")));
r_264 = { let mut __t = t_73; let __v = t_228; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_229 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_230 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_231 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_232 = __f0.clone();
v_233 = __f1.clone();
v_234 = __f2.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_235 = __f0.clone();
v_236 = __f1.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_237 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_238 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_239 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_240 = __f0.clone();
v_241 = __f1.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_242 = __f0.clone();
v_243 = __f1.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_244 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_245 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_246 = __f0.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_247 = __f0.clone();
v_248 = __f1.clone();
v_249 = __f2.clone();
v_250 = __f3.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_251 = __f0.clone();
v_252 = __f1.clone();
v_253 = __f2.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_254 = __f0.clone();
v_255 = __f1.clone();
v_256 = __f2.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_257 = __f0.clone();
v_258 = __f1.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_259 = __f0.clone();
v_260 = __f1.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_261 = __f0.clone();
v_262 = __f1.clone();
r_264 = t_73;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_263 = __f0.clone();
r_264 = t_73;
}
_ => {
__nm_trap();
}
}
}
t_73 = r_264;
t_75 = (t_75).wrapping_add(1u64);
}
x_265 = t_73;
r_266 = x_265;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_266;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_1: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_2: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_3: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_5: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_6: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut r_7: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut x_19: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_30: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_31: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_33: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_35: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_36: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_37: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
let mut r_41: u8 = 0u8;
let mut t_42: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut r_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_53: Arc<str> = Arc::<str>::from("");
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_64: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_65: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_66: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_68: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_69: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_70: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_71: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_73: u8 = 0u8;
let mut r_74: u8 = 0u8;
let mut r_75: u8 = 0u8;
let mut t_76: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut r_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_92: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_93: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut v_96: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_97: Arc<str> = Arc::<str>::from("");
let mut v_98: Arc<str> = Arc::<str>::from("");
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Arc<str> = Arc::<str>::from("");
let mut v_101: Arc<str> = Arc::<str>::from("");
let mut v_102: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_103: Arc<str> = Arc::<str>::from("");
let mut v_104: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_105: Arc<str> = Arc::<str>::from("");
let mut v_106: Arc<str> = Arc::<str>::from("");
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_108: Arc<str> = Arc::<str>::from("");
let mut v_109: Arc<str> = Arc::<str>::from("");
let mut v_110: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Arc<str> = Arc::<str>::from("");
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut v_114: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_115: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_116: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut v_118: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_119: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_121: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_123: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
let mut t_127: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_128: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_129: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_130: u64 = 0u64;
let mut t_131: u64 = 0u64;
let mut t_133: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_134: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_135: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_136: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_137: u64 = 0u64;
let mut t_138: u64 = 0u64;
let mut t_140: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_141: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_142: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_143: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_144: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_145: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_146: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_147: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_148: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_149: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_151: u8 = 0u8;
let mut r_152: u8 = 0u8;
let mut r_153: u8 = 0u8;
let mut t_154: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut r_168: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_170: Tstd_Tuple2_cd9fd621 = Tstd_Tuple2_cd9fd621::__nm_zero();
let mut t_171: u64 = 0u64;
let mut t_172: u64 = 0u64;
let mut t_174: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_175: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_176: Arc<Vec<Tstrata_types_AutomationStepDef>> = Arc::new(Vec::new());
let mut t_177: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_178: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_179: u64 = 0u64;
let mut t_180: u64 = 0u64;
let mut t_182: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_183: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_184: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_185: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_186: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_187: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_188: u64 = 0u64;
let mut t_189: u64 = 0u64;
let mut t_191: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_192: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_193: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_194: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_195: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_196: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_197: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_198: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_199: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_200: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_201: u8 = 0u8;
let mut r_202: u8 = 0u8;
let mut r_203: u8 = 0u8;
let mut t_204: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_205: Arc<str> = Arc::<str>::from("");
let mut t_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Arc<str> = Arc::<str>::from("");
let mut r_214: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_215: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_217: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_218: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_219: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_220: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_221: u64 = 0u64;
let mut t_222: u64 = 0u64;
let mut t_224: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_225: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_226: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_227: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_228: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_229: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_230: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_231: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_232: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_233: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_234: u8 = 0u8;
let mut r_235: u8 = 0u8;
let mut r_236: u8 = 0u8;
let mut t_237: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Arc<str> = Arc::<str>::from("");
let mut t_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut r_247: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_248: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_249: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_250: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_251: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_252: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_253: Arc<str> = Arc::<str>::from("");
let mut v_254: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_255: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_256: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_257: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_258: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_259: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_260: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_261: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_262: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_263: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_264: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_265: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_266: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_267: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_268: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_269: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_270: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_271: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_272: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_273: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_274: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_275: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_276: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_277: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_278: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_279: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_280: u32 = 0u32;
let mut v_281: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_282: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_283: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_284: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_285: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_286: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_287: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_288: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_11.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_2 = Arc::new(Vec::<Tstd_Tuple2_cd9fd621>::new());
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_entries_1ebcd521(v_1);
}
_ => {
__nm_trap();
}
}
}
t_3 = a0.f_7.clone();
t_4 = k_std_map_values_c92b1204(t_3);
t_5 = a0.f_12.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_7 = Arc::new(Vec::<Tstrata_types_TenantOperationDef>::new());
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_6 = __f0.clone();
r_7 = k_std_map_values_bea09c15(v_6);
}
_ => {
__nm_trap();
}
}
}
t_8 = a1;
t_10 = 0u64;
t_11 = (r_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = r_7[__nm_ix(t_10)].clone();
t_13 = t_9.f_6.clone();
t_14 = t_8;
t_16 = 0u64;
t_17 = (t_13.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_13[__nm_ix(t_16)].clone();
x_19 = t_15;
{ let __nm_s = x_19;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
t_23 = k_std_map_keys_3954ef05(v_22);
t_24 = t_14;
t_26 = 0u64;
t_27 = (t_23.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_23[__nm_ix(t_26)].clone();
t_29 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_30 = a0.f_1.clone();
t_31 = k_std_map_get_72d7be2b_u(t_29, t_30, v_21.clone());
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_41 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_34 = v_32.f_2.clone();
t_35 = k_std_map_get_57f6cd71_u(t_33, t_34, t_25.clone());
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_40 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_36 = __f0.clone();
t_37 = v_36.f_9.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_39 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_38 = __f0.clone();
r_39 = 1u8;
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
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
if (r_41) != 0 {
t_42 = t_9.f_0.clone();
t_43 = t_42.f_0.clone();
t_44 = __nm_cat(&*(Arc::<str>::from("operation ")), &*(t_43));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(": writes computed field ")));
t_46 = v_21.f_0.clone();
t_47 = __nm_cat(&*(t_45), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(".")));
t_49 = t_25.f_0.clone();
t_50 = __nm_cat(&*(t_48), &*(t_49));
t_51 = __nm_cat(&*(t_50), &*(Arc::<str>::from(" (D-8307)")));
r_52 = { let mut __t = t_24; let __v = t_51; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_52 = t_24;
}
t_24 = r_52;
t_26 = (t_26).wrapping_add(1u64);
}
r_121 = t_24;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
v_56 = __f3.clone();
t_57 = k_std_map_keys_3954ef05(v_56);
t_58 = t_14;
t_60 = 0u64;
t_61 = (t_57.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = t_57[__nm_ix(t_60)].clone();
t_63 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_64 = a0.f_1.clone();
t_65 = k_std_map_get_72d7be2b_u(t_63, t_64, v_54.clone());
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_75 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_66 = __f0.clone();
t_67 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_68 = v_66.f_2.clone();
t_69 = k_std_map_get_57f6cd71_u(t_67, t_68, t_59.clone());
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_74 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_70 = __f0.clone();
t_71 = v_70.f_9.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_73 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_72 = __f0.clone();
r_73 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
_ => {
__nm_trap();
}
}
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
if (r_75) != 0 {
t_76 = t_9.f_0.clone();
t_77 = t_76.f_0.clone();
t_78 = __nm_cat(&*(Arc::<str>::from("operation ")), &*(t_77));
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(": writes computed field ")));
t_80 = v_54.f_0.clone();
t_81 = __nm_cat(&*(t_79), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(".")));
t_83 = t_59.f_0.clone();
t_84 = __nm_cat(&*(t_82), &*(t_83));
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" (D-8307)")));
r_86 = { let mut __t = t_58; let __v = t_85; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_86 = t_58;
}
t_58 = r_86;
t_60 = (t_60).wrapping_add(1u64);
}
r_121 = t_58;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
v_89 = __f2.clone();
r_121 = t_14;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
v_93 = __f3.clone();
v_94 = __f4.clone();
v_95 = __f5.clone();
v_96 = __f6.clone();
r_121 = t_14;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
v_100 = __f3.clone();
r_121 = t_14;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
v_103 = __f2.clone();
v_104 = __f3.clone();
r_121 = t_14;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_105 = __f0.clone();
v_106 = __f1.clone();
v_107 = __f2.clone();
v_108 = __f3.clone();
r_121 = t_14;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
v_111 = __f2.clone();
v_112 = __f3.clone();
r_121 = t_14;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_113 = __f0.clone();
v_114 = __f1.clone();
v_115 = __f2.clone();
v_116 = __f3.clone();
r_121 = t_14;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
v_119 = __f2.clone();
v_120 = __f3.clone();
r_121 = t_14;
}
_ => {
__nm_trap();
}
}
}
t_14 = r_121;
t_16 = (t_16).wrapping_add(1u64);
}
t_8 = t_14;
t_10 = (t_10).wrapping_add(1u64);
}
t_122 = t_8;
t_124 = 0u64;
t_125 = (t_4.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = t_4[__nm_ix(t_124)].clone();
t_127 = t_123.f_4.clone();
t_128 = t_122;
t_130 = 0u64;
t_131 = (t_127.len() as u64);
'l_L_132: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_130) >= (t_131)) as u8)) != 0 {
break 'l_L_132;
} else {
}
t_129 = t_127[__nm_ix(t_130)].clone();
t_133 = t_129.f_4.clone();
t_134 = k_std_map_keys_3954ef05(t_133);
t_135 = t_128;
t_137 = 0u64;
t_138 = (t_134.len() as u64);
'l_L_139: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_137) >= (t_138)) as u8)) != 0 {
break 'l_L_139;
} else {
}
t_136 = t_134[__nm_ix(t_137)].clone();
t_140 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_141 = a0.f_1.clone();
t_142 = t_123.f_1.clone();
t_143 = k_std_map_get_72d7be2b_u(t_140, t_141, t_142);
{ let __nm_s = t_143;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_153 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_144 = __f0.clone();
t_145 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_146 = v_144.f_2.clone();
t_147 = k_std_map_get_57f6cd71_u(t_145, t_146, t_136.clone());
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_152 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_148 = __f0.clone();
t_149 = v_148.f_9.clone();
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_151 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_150 = __f0.clone();
r_151 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_152 = r_151;
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
if (r_153) != 0 {
t_154 = t_123.f_0.clone();
t_155 = t_154.f_0.clone();
t_156 = __nm_cat(&*(Arc::<str>::from("workflow ")), &*(t_155));
t_157 = __nm_cat(&*(t_156), &*(Arc::<str>::from(".")));
t_158 = t_129.f_0.clone();
t_159 = __nm_cat(&*(t_157), &*(t_158));
t_160 = __nm_cat(&*(t_159), &*(Arc::<str>::from(": sets computed field ")));
t_161 = t_123.f_1.clone();
t_162 = t_161.f_0.clone();
t_163 = __nm_cat(&*(t_160), &*(t_162));
t_164 = __nm_cat(&*(t_163), &*(Arc::<str>::from(".")));
t_165 = t_136.f_0.clone();
t_166 = __nm_cat(&*(t_164), &*(t_165));
t_167 = __nm_cat(&*(t_166), &*(Arc::<str>::from(" (D-8307)")));
r_168 = { let mut __t = t_135; let __v = t_167; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_168 = t_135;
}
t_135 = r_168;
t_137 = (t_137).wrapping_add(1u64);
}
t_128 = t_135;
t_130 = (t_130).wrapping_add(1u64);
}
t_122 = t_128;
t_124 = (t_124).wrapping_add(1u64);
}
t_169 = t_122;
t_171 = 0u64;
t_172 = (r_2.len() as u64);
'l_L_173: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_171) >= (t_172)) as u8)) != 0 {
break 'l_L_173;
} else {
}
t_170 = r_2[__nm_ix(t_171)].clone();
t_174 = t_170.f_1.clone();
t_175 = t_174.f_5.clone();
t_176 = k_std_map_values_f9310c84(t_175);
t_177 = t_169;
t_179 = 0u64;
t_180 = (t_176.len() as u64);
'l_L_181: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_179) >= (t_180)) as u8)) != 0 {
break 'l_L_181;
} else {
}
t_178 = t_176[__nm_ix(t_179)].clone();
t_182 = t_178.f_0.clone();
{ let __nm_s = t_182;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_183 = __f0.clone();
v_184 = __f1.clone();
t_185 = k_std_map_keys_3954ef05(v_184);
t_186 = t_177;
t_188 = 0u64;
t_189 = (t_185.len() as u64);
'l_L_190: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_188) >= (t_189)) as u8)) != 0 {
break 'l_L_190;
} else {
}
t_187 = t_185[__nm_ix(t_188)].clone();
t_191 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_192 = a0.f_1.clone();
t_193 = k_std_map_get_72d7be2b_u(t_191, t_192, v_183.clone());
{ let __nm_s = t_193;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_203 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_194 = __f0.clone();
t_195 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_196 = v_194.f_2.clone();
t_197 = k_std_map_get_57f6cd71_u(t_195, t_196, t_187.clone());
{ let __nm_s = t_197;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_202 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_198 = __f0.clone();
t_199 = v_198.f_9.clone();
{ let __nm_s = t_199;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_201 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_200 = __f0.clone();
r_201 = 1u8;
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
_ => {
__nm_trap();
}
}
}
if (r_203) != 0 {
t_204 = t_170.f_0.clone();
t_205 = t_204.f_0.clone();
t_206 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_205));
t_207 = __nm_cat(&*(t_206), &*(Arc::<str>::from(": writes computed field ")));
t_208 = v_183.f_0.clone();
t_209 = __nm_cat(&*(t_207), &*(t_208));
t_210 = __nm_cat(&*(t_209), &*(Arc::<str>::from(".")));
t_211 = t_187.f_0.clone();
t_212 = __nm_cat(&*(t_210), &*(t_211));
t_213 = __nm_cat(&*(t_212), &*(Arc::<str>::from(" (D-8307)")));
r_214 = { let mut __t = t_186; let __v = t_213; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_214 = t_186;
}
t_186 = r_214;
t_188 = (t_188).wrapping_add(1u64);
}
r_288 = t_186;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_215 = __f0.clone();
v_216 = __f1.clone();
v_217 = __f2.clone();
t_218 = k_std_map_keys_3954ef05(v_217);
t_219 = t_177;
t_221 = 0u64;
t_222 = (t_218.len() as u64);
'l_L_223: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_221) >= (t_222)) as u8)) != 0 {
break 'l_L_223;
} else {
}
t_220 = t_218[__nm_ix(t_221)].clone();
t_224 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_225 = a0.f_1.clone();
t_226 = k_std_map_get_72d7be2b_u(t_224, t_225, v_215.clone());
{ let __nm_s = t_226;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_236 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_227 = __f0.clone();
t_228 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_229 = v_227.f_2.clone();
t_230 = k_std_map_get_57f6cd71_u(t_228, t_229, t_220.clone());
{ let __nm_s = t_230;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_235 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_231 = __f0.clone();
t_232 = v_231.f_9.clone();
{ let __nm_s = t_232;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_234 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_233 = __f0.clone();
r_234 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_235 = r_234;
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
if (r_236) != 0 {
t_237 = t_170.f_0.clone();
t_238 = t_237.f_0.clone();
t_239 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_238));
t_240 = __nm_cat(&*(t_239), &*(Arc::<str>::from(": writes computed field ")));
t_241 = v_215.f_0.clone();
t_242 = __nm_cat(&*(t_240), &*(t_241));
t_243 = __nm_cat(&*(t_242), &*(Arc::<str>::from(".")));
t_244 = t_220.f_0.clone();
t_245 = __nm_cat(&*(t_243), &*(t_244));
t_246 = __nm_cat(&*(t_245), &*(Arc::<str>::from(" (D-8307)")));
r_247 = { let mut __t = t_219; let __v = t_246; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_247 = t_219;
}
t_219 = r_247;
t_221 = (t_221).wrapping_add(1u64);
}
r_288 = t_219;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_248 = __f0.clone();
v_249 = __f1.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_250 = __f0.clone();
v_251 = __f1.clone();
v_252 = __f2.clone();
v_253 = __f3.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_254 = __f0.clone();
v_255 = __f1.clone();
v_256 = __f2.clone();
v_257 = __f3.clone();
v_258 = __f4.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_259 = __f0.clone();
v_260 = __f1.clone();
v_261 = __f2.clone();
v_262 = __f3.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_263 = __f0.clone();
v_264 = __f1.clone();
v_265 = __f2.clone();
v_266 = __f3.clone();
v_267 = __f4.clone();
v_268 = __f5.clone();
v_269 = __f6.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_270 = __f0.clone();
v_271 = __f1.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_272 = __f0.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_273 = __f0.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_274 = __f0.clone();
v_275 = __f1.clone();
v_276 = __f2.clone();
v_277 = __f3.clone();
v_278 = __f4.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_279 = __f0.clone();
v_280 = __f1.clone();
v_281 = __f2.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_282 = __f0.clone();
v_283 = __f1.clone();
v_284 = __f2.clone();
v_285 = __f3.clone();
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_288 = t_177;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_286 = __f0.clone();
v_287 = __f1.clone();
r_288 = t_177;
}
_ => {
__nm_trap();
}
}
}
t_177 = r_288;
t_179 = (t_179).wrapping_add(1u64);
}
t_169 = t_177;
t_171 = (t_171).wrapping_add(1u64);
}
return t_169;
}

pub fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("seq"); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("at"); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::<str>::from("hop"); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-post");
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_AutomationStep, mut a3: Tstrata_kernel_expr_TypeEnv, mut a4: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_8: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut x_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_17: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_18: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_19: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_20: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_23: Big = Big::default();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut v_27: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_28: Big = Big::default();
let mut x_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut r_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_40: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_41: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut r_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_45: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_46: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_47: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_48: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_50: u8 = 0u8;
let mut v_51: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut r_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_59: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_60: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut r_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_63: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_67: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_68: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_69: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_70: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_71: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_72: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_74: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_75: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_76: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_77: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_87: u64 = 0u64;
let mut t_88: Big = Big::default();
let mut t_89: u64 = 0u64;
let mut t_90: u8 = 0u8;
let mut t_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut t_93: u8 = 0u8;
let mut t_94: u8 = 0u8;
let mut r_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_99: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_100: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_101: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_102: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_104: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_105: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_106: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut v_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_108: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_109: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_111: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_112: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_113: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_114: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut r_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_121: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut r_122: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut t_123: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_124: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_125: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_126: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_127: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_128: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut v_129: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_130: u32 = 0u32;
let mut v_131: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_132: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_133: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_134: Big = Big::default();
let mut t_135: u32 = 0u32;
let mut t_136: u8 = 0u8;
let mut t_137: u32 = 0u32;
let mut t_138: u8 = 0u8;
let mut t_139: u8 = 0u8;
let mut r_140: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_141: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_142: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_143: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_144: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_145: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_146: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_147: u8 = 0u8;
let mut t_148: u8 = 0u8;
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut r_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_153: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_154: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_155: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_155 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1, v_0, v_1, a3, a4);
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
x_5 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1.clone(), v_2, v_4, a3.clone(), a4);
r_155 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_5, a1, Arc::<str>::from("record"), v_3, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
t_8 = k_std_map_empty_d25071cb();
x_9 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1.clone(), v_6, t_8, a3.clone(), a4);
r_155 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_9, a1, Arc::<str>::from("record"), v_7, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
x_14 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1.clone(), Arc::<str>::from("owner"), v_10, a3.clone(), 0u8);
x_15 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_14, a1.clone(), Arc::<str>::from("amount"), v_12, a3, 0u8);
t_16 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0, v_11);
r_155 = k_strata_kernel_definitions_report_85b650e6_u(t_16, a1, x_15);
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
v_21 = __f4.clone();
{ let __nm_s = v_18.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_23 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_22 = __f0.clone();
r_23 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_19.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_25 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_24 = __f0.clone();
r_25 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
t_26 = __nm_badd(r_23, r_25);
{ let __nm_s = v_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_28 = Big::S(0i64);
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_27 = __f0.clone();
r_28 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_29 = __nm_badd(t_26, r_28);
t_30 = Big::S(1i64);
t_31 = __nm_beq(x_29, t_30);
if (t_31) != 0 {
r_32 = a4;
} else {
r_32 = { let mut __t = a4; let __v = Arc::<str>::from("a mail names exactly one of to, address and segment"); __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
}
x_33 = r_32;
{ let __nm_s = v_18;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_35 = x_33;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_34 = __f0.clone();
r_35 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_33, a1.clone(), Arc::<str>::from("to"), v_34, a3.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
{ let __nm_s = v_19;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_38 = x_36;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_37 = __f0.clone();
r_38 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_36, a1.clone(), Arc::<str>::from("address"), v_37, a3, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_39 = r_38;
{ let __nm_s = v_20;
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_42 = x_39;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0.clone(), v_40);
r_42 = k_strata_kernel_definitions_report_85b650e6_u(t_41, a1.clone(), x_39);
}
_ => {
__nm_trap();
}
}
}
x_43 = r_42;
t_44 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_17);
r_155 = k_strata_kernel_definitions_report_85b650e6_u(t_44, a1, x_43);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
v_47 = __f2.clone();
v_48 = __f3.clone();
{ let __nm_s = v_46.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_50 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_49 = __f0.clone();
r_50 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_52 = 0u8;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_51 = __f0.clone();
r_52 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_53 = (((r_50) == (r_52)) as u8);
if (t_53) != 0 {
r_54 = { let mut __t = a4; let __v = Arc::<str>::from("a notice names exactly one of to and segment"); __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_54 = a4;
}
x_55 = r_54;
{ let __nm_s = v_46;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_57 = x_55;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_56 = __f0.clone();
r_57 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_55, a1.clone(), Arc::<str>::from("to"), v_56, a3.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
{ let __nm_s = v_47;
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_61 = x_58;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_59 = __f0.clone();
t_60 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0.clone(), v_59);
r_61 = k_strata_kernel_definitions_report_85b650e6_u(t_60, a1.clone(), x_58);
}
_ => {
__nm_trap();
}
}
}
x_62 = r_61;
t_63 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_45);
x_64 = k_strata_kernel_definitions_report_85b650e6_u(t_63, a1.clone(), x_62);
{ let __nm_s = v_48;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = x_64;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_65 = __f0.clone();
r_66 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_64, a1, Arc::<str>::from("record"), v_65, a3, 0u8);
}
_ => {
__nm_trap();
}
}
}
r_155 = r_66;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
v_69 = __f2.clone();
v_70 = __f3.clone();
v_71 = __f4.clone();
v_72 = __f5.clone();
v_73 = __f6.clone();
t_74 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_68);
r_155 = k_strata_kernel_definitions_report_85b650e6_u(t_74, a1, a4);
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
t_77 = k_std_map_entries_4149ab7c(v_76);
t_78 = a4;
t_80 = 0u64;
t_81 = (t_77.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.definitions.action_problems");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_77[__nm_ix(t_80)].clone();
t_83 = t_79.f_0.clone();
t_84 = __nm_cat(&*(Arc::<str>::from("body ")), &*(t_83));
t_85 = t_79.f_1.clone();
t_78 = k_strata_kernel_definitions_check_expr_f11bd369_u(t_78, a1.clone(), t_84, t_85, a3.clone(), 0u8);
t_80 = (t_80).wrapping_add(1u64);
}
r_155 = t_78;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_86 = __f0.clone();
t_87 = v_86.f_0.clone();
t_88 = Big::S(0i64);
if (((__nm_blt(t_88.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_88.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.action_problems", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_89 = ((__nm_btos(t_88)) as u64);
t_90 = (((t_87) == (t_89)) as u8);
t_91 = k_strata_kernel_limits_MAX_WAIT_MS_426370d3(0u8);
t_92 = v_86.f_0.clone();
t_93 = (((t_91) < (t_92)) as u8);
t_94 = ((t_90) | (t_93));
if (t_94) != 0 {
r_95 = { let mut __t = a4; let __v = Arc::<str>::from("a wait is from 1 ms to 366 days"); __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_95 = a4;
}
r_155 = r_95;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_96 = __f0.clone();
r_155 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1, Arc::<str>::from("at"), v_96, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
v_100 = __f3.clone();
v_101 = __f4.clone();
{ let __nm_s = v_98;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
{ let __nm_s = v_99;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_102 = k_std_map_empty_709d5aea();
r_106 = Tstd_Tuple2_4f77ba47 { f_0: t_102, f_1: a4 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_103 = __f0.clone();
t_104 = k_std_map_empty_709d5aea();
t_105 = { let mut __t = a4; let __v = Arc::<str>::from("a branch names both an object type and a record, or neither"); __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
r_106 = Tstd_Tuple2_4f77ba47 { f_0: t_104, f_1: t_105 };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_106;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_107 = __f0.clone();
{ let __nm_s = v_99;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_108 = k_std_map_empty_709d5aea();
t_109 = { let mut __t = a4; let __v = Arc::<str>::from("a branch names both an object type and a record, or neither"); __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
r_121 = Tstd_Tuple2_4f77ba47 { f_0: t_108, f_1: t_109 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_110 = __f0.clone();
x_111 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1.clone(), Arc::<str>::from("record"), v_110, a3.clone(), 0u8);
t_112 = k_std_map_empty_709d5aea();
x_113 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0, v_107.clone(), t_112);
t_114 = x_113.f_0.clone();
t_115 = x_113.f_1.clone();
t_116 = ((t_115) ^ (1u8));
if (t_116) != 0 {
t_117 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(": unknown object type ")));
t_118 = v_107.f_0.clone();
t_119 = __nm_cat(&*(t_117), &*(t_118));
r_120 = { let mut __t = x_111; let __v = t_119; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_120 = x_111;
}
r_121 = Tstd_Tuple2_4f77ba47 { f_0: t_114, f_1: r_120 };
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
t_123 = r_122.f_1.clone();
t_124 = r_122.f_0.clone();
t_125 = a3.f_1.clone();
t_126 = a3.f_2.clone();
t_127 = a3.f_3.clone();
t_128 = Tstrata_kernel_expr_TypeEnv { f_0: t_124, f_1: t_125, f_2: t_126, f_3: t_127 };
r_155 = k_strata_kernel_definitions_check_expr_f11bd369_u(t_123, a1, Arc::<str>::from("condition"), v_97, t_128, 1u8);
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
v_131 = __f2.clone();
t_132 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_129);
x_133 = k_strata_kernel_definitions_report_85b650e6_u(t_132, a1, a4);
t_134 = Big::S(0i64);
if (((__nm_blt(t_134.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_134.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.action_problems", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_135 = ((__nm_btos(t_134)) as u32);
t_136 = (((v_130) == (t_135)) as u8);
t_137 = k_strata_kernel_limits_MAX_FAN_OUT_BATCH_5533b45b(0u8);
t_138 = (((v_130) > (t_137)) as u8);
t_139 = ((t_136) | (t_138));
if (t_139) != 0 {
r_140 = { let mut __t = x_133; let __v = Arc::<str>::from("a fan-out batch is from 1 to 100"); __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_140 = x_133;
}
r_155 = r_140;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
v_143 = __f2.clone();
v_144 = __f3.clone();
t_145 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_146 = a0.f_6.clone();
t_147 = k_std_map_has_de378564_u(t_145, t_146, v_141.clone());
t_148 = ((t_147) ^ (1u8));
if (t_148) != 0 {
t_149 = __nm_cat(&*(a1), &*(Arc::<str>::from(": unknown policy ")));
t_150 = v_141.f_0.clone();
t_151 = __nm_cat(&*(t_149), &*(t_150));
r_152 = { let mut __t = a4; let __v = t_151; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_152 = a4;
}
r_155 = r_152;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_155 = a4;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_153 = __f0.clone();
v_154 = __f1.clone();
r_155 = a4;
}
_ => {
__nm_trap();
}
}
}
return r_155;
}

pub fn k_strata_kernel_definitions_all_steps_a0492d2e(mut a0: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_30: Arc<str> = Arc::<str>::from("");
let mut v_31: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_50: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.all_steps");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = { let mut __t = t_1; let __v = t_2.clone(); __nm_push("strata.kernel.definitions.all_steps", &mut __t, __v); __t };
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
v_21 = __f4.clone();
v_22 = __f5.clone();
v_23 = __f6.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
v_26 = __f2.clone();
v_27 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
v_30 = __f2.clone();
v_31 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
v_39 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
v_43 = __f3.clone();
t_44 = k_strata_kernel_definitions_all_steps_a0492d2e(v_42);
t_45 = k_strata_kernel_definitions_all_steps_a0492d2e(v_43);
r_50 = k_std_array_concat_3be11c0c_u(t_44, t_45);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
v_48 = __f2.clone();
v_49 = __f3.clone();
r_50 = Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}
_ => {
__nm_trap();
}
}
}
t_1 = k_std_array_concat_3be11c0c_u(t_6, r_50);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_definitions_any_event_para_de22ebc2(mut a0: u8) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = Arc::new(Vec::<Arc<str>>::new());
t_2 = { let mut __t = t_1; let __v = Arc::<str>::from("seq"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("at"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::<str>::from("hop"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::<str>::from("transition"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::<str>::from("person"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::<str>::from("segment"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::<str>::from("reason"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::<str>::from("owner"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = Arc::<str>::from("unit"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = Arc::<str>::from("amount"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = Arc::<str>::from("balance"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = Arc::<str>::from("balance_before"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::<str>::from("entry_sequence"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("setting"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = Arc::<str>::from("level"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = Arc::<str>::from("subject"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = Arc::<str>::from("schedule"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = Arc::<str>::from("due_at"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = Arc::<str>::from("endpoint"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = Arc::<str>::from("event_id"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_22 = { let mut __t = t_21; let __v = Arc::<str>::from("body"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_23 = { let mut __t = t_22; let __v = Arc::<str>::from("kind"); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
return k_std_set_of_array_7ceb5b19_u(t_0, t_23);
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02(mut a0: Tstrata_types_AutomationDef) -> Tstd_Set_284063f7 {
let mut t_0: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_17: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_5.clone();
t_1 = k_std_map_entries_34121954(t_0);
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_definitions_any_event_para_de22ebc2(0u8);
t_7 = k_std_set_insert_9d1a40e7_u(t_5, t_6, Arc::<str>::from("member"));
t_8 = k_std_set_insert_9d1a40e7_u(t_4, t_7, Arc::<str>::from("webhook_event"));
t_9 = k_std_set_insert_9d1a40e7_u(t_3, t_8, Arc::<str>::from("webhook_endpoint"));
t_10 = k_std_set_insert_9d1a40e7_u(t_2, t_9, Arc::<str>::from("webhook_body"));
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_1.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.definitions.automation_params");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_1[__nm_ix(t_13)].clone();
t_16 = t_12.f_1.clone();
t_17 = t_16.f_0.clone();
t_18 = k_strata_kernel_definitions_step_outputs_074a3eea(t_17);
t_19 = t_11;
t_21 = 0u64;
t_22 = (t_18.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.definitions.automation_params");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_18[__nm_ix(t_21)].clone();
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = t_12.f_0.clone();
t_26 = t_25.f_0.clone();
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from("_")));
t_28 = __nm_cat(&*(t_27), &*(t_20));
t_19 = k_std_set_insert_9d1a40e7_u(t_24, t_19, t_28);
t_21 = (t_21).wrapping_add(1u64);
}
t_11 = t_19;
t_13 = (t_13).wrapping_add(1u64);
}
return t_11;
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_1: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut x_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_13: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Big = Big::default();
let mut t_19: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Big = Big::default();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut r_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_34: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_35: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut x_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_45: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut t_52: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut r_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_60: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut r_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_65: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_66: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_67: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_68: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_69: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_73: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_74: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_76: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_77: u64 = 0u64;
let mut t_78: u64 = 0u64;
let mut t_80: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut x_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_86: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_89: u64 = 0u64;
let mut t_90: u64 = 0u64;
let mut t_92: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_93: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut r_99: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_100: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_101: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut v_102: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut t_103: u32 = 0u32;
let mut t_104: Big = Big::default();
let mut t_105: u32 = 0u32;
let mut t_106: u8 = 0u8;
let mut t_107: u32 = 0u32;
let mut t_108: u32 = 0u32;
let mut t_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut r_112: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_113: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_114: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_115: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_116: u64 = 0u64;
let mut t_117: u64 = 0u64;
let mut r_118: u8 = 0u8;
let mut t_119: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_120: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: u64 = 0u64;
let mut r_123: u8 = 0u8;
let mut t_124: u8 = 0u8;
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut r_126: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_127: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_128: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_129: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_130: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_131: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_132: u64 = 0u64;
let mut t_133: u64 = 0u64;
let mut r_134: u8 = 0u8;
let mut r_135: u8 = 0u8;
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut r_137: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_138: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_139: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_140: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_141: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_142: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_143: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_144: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_146: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_147: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_149: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_151: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_153: Arc<str> = Arc::<str>::from("");
let mut v_154: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_155: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_156: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_157: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_158: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_159: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_160: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_161: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_162: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_163: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_164: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_165: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_166: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_167: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_168: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_169: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_170: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_171: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_172: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_173: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_174: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_175: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_176: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_177: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_178: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_179: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_180: u32 = 0u32;
let mut v_181: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_182: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_183: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_184: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_185: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_186: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_187: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_188: u8 = 0u8;
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: u64 = 0u64;
let mut t_191: Big = Big::default();
let mut t_192: u64 = 0u64;
let mut t_193: u8 = 0u8;
let mut t_194: u64 = 0u64;
let mut t_195: u64 = 0u64;
let mut t_196: u8 = 0u8;
let mut t_197: u8 = 0u8;
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut r_199: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_200: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_201: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_202: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_203: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut x_204: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_205: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut x_206: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_207: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_208: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_209: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_210: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_211: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_212: u64 = 0u64;
let mut t_213: u64 = 0u64;
let mut t_215: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_216: u8 = 0u8;
let mut t_217: u8 = 0u8;
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut r_222: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_223: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_224: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_225: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_11.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_225 = a2;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_1 = __f0.clone();
t_2 = k_std_map_values_e7ba4442(v_1);
t_3 = a2;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = t_4.f_0.clone();
t_9 = t_8.f_0.clone();
x_10 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_9));
t_11 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_12 = a0.f_7.clone();
t_13 = t_4.f_0.clone();
t_14 = k_std_map_has_7cb01060_u(t_11, t_12, t_13);
if (t_14) != 0 {
t_15 = __nm_cat(&*(x_10.clone()), &*(Arc::<str>::from(": the id is taken by a field workflow")));
r_16 = { let mut __t = t_3; let __v = t_15; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_16 = t_3;
}
x_17 = r_16;
t_18 = k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(0u8);
t_19 = t_4.f_5.clone();
t_20 = k_std_map_size_a1607198(t_19);
t_21 = __nm_blt(t_18, t_20);
if (t_21) != 0 {
t_22 = __nm_cat(&*(x_10.clone()), &*(Arc::<str>::from(": ")));
t_23 = t_4.f_5.clone();
t_24 = k_std_map_size_a1607198(t_23);
t_25 = __nm_bdec(t_24);
t_26 = __nm_cat(&*(t_22), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" steps is more than the maximum of ")));
t_28 = k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(0u8);
t_29 = __nm_bdec(t_28);
t_30 = __nm_cat(&*(t_27), &*(t_29));
r_31 = { let mut __t = x_17; let __v = t_30; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_31 = x_17;
}
x_32 = r_31;
t_33 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_34 = t_4.f_5.clone();
t_35 = t_4.f_4.clone();
x_36 = k_std_map_has_03842140_u(t_33, t_34, t_35);
t_37 = ((x_36) ^ (1u8));
if (t_37) != 0 {
t_38 = __nm_cat(&*(x_10.clone()), &*(Arc::<str>::from(": unknown start step ")));
t_39 = t_4.f_4.clone();
t_40 = t_39.f_0.clone();
t_41 = __nm_cat(&*(t_38), &*(t_40));
r_42 = { let mut __t = x_32; let __v = t_41; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_42 = x_32;
}
x_43 = r_42;
t_44 = t_4.f_2.clone();
t_45 = t_44.f_0.clone();
t_46 = k_std_set_elements_7ed4fff1(t_45);
t_47 = x_43;
t_49 = 0u64;
t_50 = (t_46.len() as u64);
'l_L_51: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_46[__nm_ix(t_49)].clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_53 = k_std_set_has_4580e789_u(t_52, a1.clone(), t_48.clone());
t_54 = ((t_53) ^ (1u8));
if (t_54) != 0 {
t_55 = __nm_cat(&*(x_10.clone()), &*(Arc::<str>::from(": unknown role ")));
t_56 = t_48.f_0.clone();
t_57 = __nm_cat(&*(t_55), &*(t_56));
r_58 = { let mut __t = t_47; let __v = t_57; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_58 = t_47;
}
x_59 = r_58;
t_60 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_61 = k_strata_types_RoleId_eq_72a603d0_u(t_48, t_60);
if (t_61) != 0 {
t_62 = __nm_cat(&*(x_10.clone()), &*(Arc::<str>::from(": everyone already holds public")));
r_63 = { let mut __t = x_59; let __v = t_62; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_63 = x_59;
}
t_47 = r_63;
t_49 = (t_49).wrapping_add(1u64);
}
x_64 = t_47;
t_65 = k_std_map_empty_709d5aea();
t_66 = k_strata_kernel_definitions_automation_par_baa4ee02(t_4.clone());
t_67 = a0.f_1.clone();
x_68 = Tstrata_kernel_expr_TypeEnv { f_0: t_65, f_1: t_66, f_2: a1.clone(), f_3: t_67 };
t_69 = t_4.f_3.clone();
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_71 = x_64;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_70 = __f0.clone();
r_71 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_64, x_10.clone(), Arc::<str>::from("run key"), v_70, x_68.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
t_73 = t_4.f_5.clone();
t_74 = k_std_map_entries_34121954(t_73);
t_75 = x_72;
t_77 = 0u64;
t_78 = (t_74.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
t_76 = t_74[__nm_ix(t_77)].clone();
t_80 = t_76.f_1.clone();
t_81 = __nm_cat(&*(x_10.clone()), &*(Arc::<str>::from(".")));
t_82 = t_76.f_0.clone();
t_83 = t_82.f_0.clone();
x_84 = __nm_cat(&*(t_81), &*(t_83));
t_85 = t_76.f_1.clone();
t_86 = k_strata_kernel_definitions_successors_6c8b892d(t_85);
t_87 = t_75;
t_89 = 0u64;
t_90 = (t_86.len() as u64);
'l_L_91: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_89) >= (t_90)) as u8)) != 0 {
break 'l_L_91;
} else {
}
t_88 = t_86[__nm_ix(t_89)].clone();
t_92 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_93 = t_4.f_5.clone();
t_94 = k_std_map_has_03842140_u(t_92, t_93, t_88.clone());
t_95 = ((t_94) ^ (1u8));
if (t_95) != 0 {
t_96 = __nm_cat(&*(x_84.clone()), &*(Arc::<str>::from(": unknown step ")));
t_97 = t_88.f_0.clone();
t_98 = __nm_cat(&*(t_96), &*(t_97));
r_99 = { let mut __t = t_87; let __v = t_98; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_99 = t_87;
}
t_87 = r_99;
t_89 = (t_89).wrapping_add(1u64);
}
x_100 = t_87;
t_101 = t_80.f_2.clone();
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_138 = x_100;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_102 = __f0.clone();
t_103 = v_102.f_0.clone();
t_104 = Big::S(0i64);
if (((__nm_blt(t_104.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_104.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.automation_problems", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_105 = ((__nm_btos(t_104)) as u32);
t_106 = (((t_103) == (t_105)) as u8);
t_107 = v_102.f_0.clone();
t_108 = k_strata_kernel_limits_MAX_STEP_ATTEMPTS_43a21dcc(0u8);
t_109 = (((t_107) > (t_108)) as u8);
t_110 = ((t_106) | (t_109));
if (t_110) != 0 {
t_111 = __nm_cat(&*(x_84.clone()), &*(Arc::<str>::from(": retry attempts outside 1 to 10")));
r_112 = { let mut __t = x_100; let __v = t_111; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_112 = x_100;
}
x_113 = r_112;
t_114 = v_102.f_1.clone();
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_118 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_115 = __f0.clone();
t_116 = k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(0u8);
t_117 = v_115.f_0.clone();
r_118 = (((t_116) < (t_117)) as u8);
}
_ => {
__nm_trap();
}
}
}
t_119 = v_102.f_2.clone();
{ let __nm_s = t_119;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_123 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_120 = __f0.clone();
t_121 = k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(0u8);
t_122 = v_120.f_0.clone();
r_123 = (((t_121) < (t_122)) as u8);
}
_ => {
__nm_trap();
}
}
}
t_124 = ((r_118) | (r_123));
if (t_124) != 0 {
t_125 = __nm_cat(&*(x_84.clone()), &*(Arc::<str>::from(": a retry delay is longer than one day")));
r_126 = { let mut __t = x_113; let __v = t_125; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_126 = x_113;
}
x_127 = r_126;
t_128 = v_102.f_1.clone();
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_135 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_129 = __f0.clone();
t_130 = v_102.f_2.clone();
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_134 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_131 = __f0.clone();
t_132 = v_131.f_0.clone();
t_133 = v_129.f_0.clone();
r_134 = (((t_132) < (t_133)) as u8);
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
if (r_135) != 0 {
t_136 = __nm_cat(&*(x_84.clone()), &*(Arc::<str>::from(": the first retry delay is longer than the maximum delay")));
r_137 = { let mut __t = x_127; let __v = t_136; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_137 = x_127;
}
r_138 = r_137;
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
t_140 = t_80.f_3.clone();
{ let __nm_s = t_140;
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_201 = x_139;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_141 = __f0.clone();
t_142 = t_80.f_0.clone();
{ let __nm_s = t_142;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_145 = __f0.clone();
v_146 = __f1.clone();
v_147 = __f2.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_148 = __f0.clone();
v_149 = __f1.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_150 = __f0.clone();
v_151 = __f1.clone();
v_152 = __f2.clone();
v_153 = __f3.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_154 = __f0.clone();
v_155 = __f1.clone();
v_156 = __f2.clone();
v_157 = __f3.clone();
v_158 = __f4.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
v_161 = __f2.clone();
v_162 = __f3.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_163 = __f0.clone();
v_164 = __f1.clone();
v_165 = __f2.clone();
v_166 = __f3.clone();
v_167 = __f4.clone();
v_168 = __f5.clone();
v_169 = __f6.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_170 = __f0.clone();
v_171 = __f1.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_172 = __f0.clone();
r_188 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_173 = __f0.clone();
r_188 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_174 = __f0.clone();
v_175 = __f1.clone();
v_176 = __f2.clone();
v_177 = __f3.clone();
v_178 = __f4.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_179 = __f0.clone();
v_180 = __f1.clone();
v_181 = __f2.clone();
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_182 = __f0.clone();
v_183 = __f1.clone();
v_184 = __f2.clone();
v_185 = __f3.clone();
r_188 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_188 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_186 = __f0.clone();
v_187 = __f1.clone();
r_188 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_188) != 0 {
t_189 = __nm_cat(&*(x_84.clone()), &*(Arc::<str>::from(": a wait or an approval has no attempt timeout")));
r_200 = { let mut __t = x_139; let __v = t_189; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
t_190 = v_141.f_0.clone();
t_191 = Big::S(0i64);
if (((__nm_blt(t_191.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_191.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.automation_problems", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_192 = ((__nm_btos(t_191)) as u64);
t_193 = (((t_190) == (t_192)) as u8);
t_194 = k_strata_kernel_limits_MAX_STEP_TIMEOUT_MS_011e3d9e(0u8);
t_195 = v_141.f_0.clone();
t_196 = (((t_194) < (t_195)) as u8);
t_197 = ((t_193) | (t_196));
if (t_197) != 0 {
t_198 = __nm_cat(&*(x_84.clone()), &*(Arc::<str>::from(": a timeout is from 1 ms to 15 minutes")));
r_199 = { let mut __t = x_139; let __v = t_198; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_199 = x_139;
}
r_200 = r_199;
}
r_201 = r_200;
}
_ => {
__nm_trap();
}
}
}
x_202 = r_201;
t_203 = t_80.f_0.clone();
x_204 = k_strata_kernel_definitions_action_problem_2aef0e8b_u(a0.clone(), x_84.clone(), t_203, x_68.clone(), x_202);
t_205 = t_80.f_0.clone();
t_75 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u(a0.clone(), t_4.clone(), x_84, t_205, x_68.clone(), x_204);
t_77 = (t_77).wrapping_add(1u64);
}
x_206 = t_75;
if (x_36) != 0 {
x_207 = k_strata_kernel_definitions_reachable_57415fd5(t_4.clone());
t_208 = t_4.f_5.clone();
t_209 = k_std_map_keys_53488080(t_208);
t_210 = x_206;
t_212 = 0u64;
t_213 = (t_209.len() as u64);
'l_L_214: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_212) >= (t_213)) as u8)) != 0 {
break 'l_L_214;
} else {
}
t_211 = t_209[__nm_ix(t_212)].clone();
t_215 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_216 = k_std_set_has_e2a6fbc2_u(t_215, x_207.clone(), t_211.clone());
t_217 = ((t_216) ^ (1u8));
if (t_217) != 0 {
t_218 = __nm_cat(&*(x_10.clone()), &*(Arc::<str>::from(".")));
t_219 = t_211.f_0.clone();
t_220 = __nm_cat(&*(t_218), &*(t_219));
t_221 = __nm_cat(&*(t_220), &*(Arc::<str>::from(": cannot be reached from the start step")));
r_222 = { let mut __t = t_210; let __v = t_221; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_222 = t_210;
}
t_210 = r_222;
t_212 = (t_212).wrapping_add(1u64);
}
r_223 = t_210;
} else {
r_223 = x_206;
}
x_224 = r_223;
t_3 = x_224;
t_5 = (t_5).wrapping_add(1u64);
}
r_225 = t_3;
}
_ => {
__nm_trap();
}
}
}
return r_225;
}

pub fn k_strata_kernel_definitions_capability_ref_7266ebaf_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> Tstd_Option_ac72a09a {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut x_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_strata_kernel_capabilities_is_product_fo_509ee255(a1.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
r_2 = 1u8;
} else {
r_2 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a1.clone());
}
x_3 = r_2;
t_4 = ((x_3) ^ (1u8));
if (t_4) != 0 {
t_5 = __nm_cat(&*(Arc::<str>::from("unknown capability ")), &*(a1));
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_5)) };
} else {
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
return r_6;
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u(mut a0: Arc<Vec<Arc<str>>>, mut a1: Arc<str>, mut a2: Arc<str>, mut a3: Tstrata_types_Expr, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut x_1: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_2: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut r_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut r_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut r_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(a4);
x_1 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a3, t_0);
{ let __nm_s = x_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = v_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_38 = a0;
}
__nm_Tstrata_types_Shape::C1 => {
if (a5) != 0 {
t_3 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_4 = __nm_cat(&*(t_3), &*(a2));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(" is ")));
t_6 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_7 = __nm_cat(&*(t_5), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(", not a truth value")));
r_9 = { let mut __t = a0; let __v = t_8; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_9 = a0;
}
r_38 = r_9;
}
__nm_Tstrata_types_Shape::C2 => {
if (a5) != 0 {
t_10 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_11 = __nm_cat(&*(t_10), &*(a2));
t_12 = __nm_cat(&*(t_11), &*(Arc::<str>::from(" is ")));
t_13 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_14 = __nm_cat(&*(t_12), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(", not a truth value")));
r_16 = { let mut __t = a0; let __v = t_15; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_16 = a0;
}
r_38 = r_16;
}
__nm_Tstrata_types_Shape::C3 => {
if (a5) != 0 {
t_17 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_18 = __nm_cat(&*(t_17), &*(a2));
t_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(" is ")));
t_20 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_21 = __nm_cat(&*(t_19), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(", not a truth value")));
r_23 = { let mut __t = a0; let __v = t_22; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_23 = a0;
}
r_38 = r_23;
}
__nm_Tstrata_types_Shape::C4 => {
if (a5) != 0 {
t_24 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_25 = __nm_cat(&*(t_24), &*(a2));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" is ")));
t_27 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_28 = __nm_cat(&*(t_26), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(", not a truth value")));
r_30 = { let mut __t = a0; let __v = t_29; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_30 = a0;
}
r_38 = r_30;
}
__nm_Tstrata_types_Shape::C5 => {
if (a5) != 0 {
t_31 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_32 = __nm_cat(&*(t_31), &*(a2));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(" is ")));
t_34 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_35 = __nm_cat(&*(t_33), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(", not a truth value")));
r_37 = { let mut __t = a0; let __v = t_36; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_37 = a0;
}
r_38 = r_37;
}
__nm_Tstrata_types_Shape::C6 => {
r_38 = a0;
}
_ => {
__nm_trap();
}
}
}
r_44 = r_38;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_39 = __f0.clone();
t_40 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_41 = __nm_cat(&*(t_40), &*(a2));
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(": ")));
t_43 = __nm_cat(&*(t_42), &*(v_39));
r_44 = { let mut __t = a0; let __v = t_43; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93(mut a0: Tstrata_types_TriggerEvent) -> Tstd_Set_284063f7 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_33: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_34: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_45: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_53: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_68: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_69: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_74: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = k_std_array_concat_2da9cacc_u(t_2, t_3);
r_74 = k_std_set_of_array_7ceb5b19_u(t_1, t_4);
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_9 = Arc::new(Vec::<Arc<str>>::new());
t_10 = { let mut __t = t_9; let __v = Arc::<str>::from("transition"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_11 = k_std_array_concat_2da9cacc_u(t_8, t_10);
r_74 = k_std_set_of_array_7ceb5b19_u(t_7, t_11);
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_15 = Arc::new(Vec::<Arc<str>>::new());
t_16 = k_std_array_concat_2da9cacc_u(t_14, t_15);
r_74 = k_std_set_of_array_7ceb5b19_u(t_13, t_16);
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_17 = __f0.clone();
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_20 = Arc::new(Vec::<Arc<str>>::new());
t_21 = { let mut __t = t_20; let __v = Arc::<str>::from("person"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_22 = { let mut __t = t_21; let __v = Arc::<str>::from("segment"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_23 = { let mut __t = t_22; let __v = Arc::<str>::from("reason"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_24 = k_std_array_concat_2da9cacc_u(t_19, t_23);
r_74 = k_std_set_of_array_7ceb5b19_u(t_18, t_24);
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_28 = Arc::new(Vec::<Arc<str>>::new());
t_29 = { let mut __t = t_28; let __v = Arc::<str>::from("person"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_30 = { let mut __t = t_29; let __v = Arc::<str>::from("segment"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_31 = { let mut __t = t_30; let __v = Arc::<str>::from("reason"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_32 = k_std_array_concat_2da9cacc_u(t_27, t_31);
r_74 = k_std_set_of_array_7ceb5b19_u(t_26, t_32);
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_33 = __f0.clone();
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_35 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_36 = Arc::new(Vec::<Arc<str>>::new());
t_37 = { let mut __t = t_36; let __v = Arc::<str>::from("owner"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_38 = { let mut __t = t_37; let __v = Arc::<str>::from("unit"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_39 = { let mut __t = t_38; let __v = Arc::<str>::from("amount"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_40 = { let mut __t = t_39; let __v = Arc::<str>::from("balance"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_41 = { let mut __t = t_40; let __v = Arc::<str>::from("balance_before"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_42 = { let mut __t = t_41; let __v = Arc::<str>::from("entry_sequence"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_43 = { let mut __t = t_42; let __v = Arc::<str>::from("reason"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_44 = k_std_array_concat_2da9cacc_u(t_35, t_43);
r_74 = k_std_set_of_array_7ceb5b19_u(t_34, t_44);
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_45 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_47 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_48 = Arc::new(Vec::<Arc<str>>::new());
t_49 = { let mut __t = t_48; let __v = Arc::<str>::from("setting"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_50 = { let mut __t = t_49; let __v = Arc::<str>::from("level"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_51 = { let mut __t = t_50; let __v = Arc::<str>::from("subject"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_52 = k_std_array_concat_2da9cacc_u(t_47, t_51);
r_74 = k_std_set_of_array_7ceb5b19_u(t_46, t_52);
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_53 = __f0.clone();
t_54 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_55 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_56 = Arc::new(Vec::<Arc<str>>::new());
t_57 = { let mut __t = t_56; let __v = Arc::<str>::from("schedule"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_58 = { let mut __t = t_57; let __v = Arc::<str>::from("due_at"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_59 = k_std_array_concat_2da9cacc_u(t_55, t_58);
r_74 = k_std_set_of_array_7ceb5b19_u(t_54, t_59);
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_60 = __f0.clone();
t_61 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_62 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_63 = Arc::new(Vec::<Arc<str>>::new());
t_64 = { let mut __t = t_63; let __v = Arc::<str>::from("endpoint"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_65 = { let mut __t = t_64; let __v = Arc::<str>::from("event_id"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_66 = { let mut __t = t_65; let __v = Arc::<str>::from("body"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_67 = k_std_array_concat_2da9cacc_u(t_62, t_66);
r_74 = k_std_set_of_array_7ceb5b19_u(t_61, t_67);
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_68 = __f0.clone();
t_69 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_71 = Arc::new(Vec::<Arc<str>>::new());
t_72 = { let mut __t = t_71; let __v = Arc::<str>::from("kind"); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_73 = k_std_array_concat_2da9cacc_u(t_70, t_72);
r_74 = k_std_set_of_array_7ceb5b19_u(t_69, t_73);
}
_ => {
__nm_trap();
}
}
}
return r_74;
}

pub fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TriggerEvent, mut a2: Arc<str>, mut a3: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_5: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_7: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_9: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_10: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_16: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_17: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0.clone();
r_20 = a3;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_20 = a3;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_3 = __f0.clone();
r_20 = a3;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_4);
r_20 = k_strata_kernel_definitions_report_85b650e6_u(t_5, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_6);
r_20 = k_strata_kernel_definitions_report_85b650e6_u(t_7, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0, v_8);
r_20 = k_strata_kernel_definitions_report_85b650e6_u(t_9, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_10 = __f0.clone();
t_11 = k_strata_kernel_definitions_setting_refere_52ff3485_u(a0, v_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_15 = a3;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0.clone();
t_13 = __nm_cat(&*(a2), &*(Arc::<str>::from(": ")));
t_14 = __nm_cat(&*(t_13), &*(v_12));
r_15 = { let mut __t = a3; let __v = t_14; __nm_push("strata.kernel.definitions.event_reference_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_15;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_16 = __f0.clone();
t_17 = k_strata_kernel_definitions_schedule_refer_46dec1a6_u(a0, v_16);
r_20 = k_strata_kernel_definitions_report_85b650e6_u(t_17, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_18 = __f0.clone();
r_20 = a3;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_19 = __f0.clone();
r_20 = a3;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_definitions_expr_nodes_9ca76adc(mut a0: Tstrata_types_Expr) -> Big {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut v_20: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_28: Big = Big::default();
let mut v_29: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_58: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut v_72: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_75: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut v_93: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut v_106: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Big = Big::default();
let mut t_109: Big = Big::default();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_112: Big = Big::default();
let mut t_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: Big = Big::default();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut r_119: Big = Big::default();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C4 => {
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C5 => {
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
t_9 = Big::S(1i64);
t_10 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_8);
r_119 = __nm_badd(t_9, t_10);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0.clone();
t_12 = Big::S(1i64);
t_13 = Big::S(0i64);
t_14 = t_13;
t_16 = 0u64;
t_17 = (v_11.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = v_11[__nm_ix(t_16)].clone();
t_19 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_15);
t_14 = __nm_badd(t_14, t_19);
t_16 = (t_16).wrapping_add(1u64);
}
r_119 = __nm_badd(t_12, t_14);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_20 = __f0.clone();
t_21 = Big::S(1i64);
t_22 = Big::S(0i64);
t_23 = t_22;
t_25 = 0u64;
t_26 = (v_20.len() as u64);
'l_L_27: loop {
__nm_tick("strata.kernel.definitions.expr_nodes");
if ((((t_25) >= (t_26)) as u8)) != 0 {
break 'l_L_27;
} else {
}
t_24 = v_20[__nm_ix(t_25)].clone();
t_28 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_24);
t_23 = __nm_badd(t_23, t_28);
t_25 = (t_25).wrapping_add(1u64);
}
r_119 = __nm_badd(t_21, t_23);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
t_32 = Big::S(1i64);
t_33 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_30);
t_34 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_31);
t_35 = __nm_badd(t_33, t_34);
r_119 = __nm_badd(t_32, t_35);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
t_38 = Big::S(1i64);
t_39 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_36);
t_40 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_37);
t_41 = __nm_badd(t_39, t_40);
r_119 = __nm_badd(t_38, t_41);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_42 = __f0.clone();
t_43 = Big::S(1i64);
t_44 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_42);
r_119 = __nm_badd(t_43, t_44);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_45 = __f0.clone();
t_46 = Big::S(1i64);
t_47 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_45);
r_119 = __nm_badd(t_46, t_47);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_48 = __f0.clone();
t_49 = Big::S(1i64);
t_50 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_48);
r_119 = __nm_badd(t_49, t_50);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
t_53 = Big::S(1i64);
t_54 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_51);
t_55 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_52);
t_56 = __nm_badd(t_54, t_55);
r_119 = __nm_badd(t_53, t_56);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
t_59 = Big::S(1i64);
t_60 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_57);
t_61 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_58);
t_62 = __nm_badd(t_60, t_61);
r_119 = __nm_badd(t_59, t_62);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_63 = __f0.clone();
t_64 = Big::S(1i64);
t_65 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_63);
r_119 = __nm_badd(t_64, t_65);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_66 = __f0.clone();
t_67 = Big::S(1i64);
t_68 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_66);
r_119 = __nm_badd(t_67, t_68);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_69 = __f0.clone();
t_70 = Big::S(1i64);
t_71 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_69);
r_119 = __nm_badd(t_70, t_71);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
v_75 = __f3.clone();
t_76 = Big::S(1i64);
t_77 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_72);
t_78 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_73);
t_79 = __nm_badd(t_77, t_78);
t_80 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_74);
t_81 = __nm_badd(t_79, t_80);
t_82 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_75);
t_83 = __nm_badd(t_81, t_82);
r_119 = __nm_badd(t_76, t_83);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
t_87 = Big::S(1i64);
t_88 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_84);
t_89 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_85);
t_90 = __nm_badd(t_88, t_89);
t_91 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_86);
t_92 = __nm_badd(t_90, t_91);
r_119 = __nm_badd(t_87, t_92);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_93 = __f0.clone();
v_94 = __f1.clone();
v_95 = __f2.clone();
t_96 = Big::S(1i64);
t_97 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_94);
t_98 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_95);
t_99 = __nm_badd(t_97, t_98);
r_119 = __nm_badd(t_96, t_99);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
t_102 = Big::S(1i64);
t_103 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_100);
t_104 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_101);
t_105 = __nm_badd(t_103, t_104);
r_119 = __nm_badd(t_102, t_105);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
t_108 = Big::S(1i64);
t_109 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_107);
r_119 = __nm_badd(t_108, t_109);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
t_112 = Big::S(1i64);
t_113 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_110);
t_114 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_111);
t_115 = __nm_badd(t_113, t_114);
r_119 = __nm_badd(t_112, t_115);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_116 = __f0.clone();
t_117 = Big::S(1i64);
t_118 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_116);
r_119 = __nm_badd(t_117, t_118);
}
_ => {
__nm_trap();
}
}
}
return r_119;
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Arc<str>, mut a5: Tstd_Set_284063f7, mut a6: Tstd_Set_a4e5261e, mut a7: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u8 = 0u8;
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Big = Big::default();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_27: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_28: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a2.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = a2.f_0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from(": unknown object type ")), &*(t_3));
t_5 = __nm_cat(&*(a1), &*(t_4));
r_29 = { let mut __t = a7; let __v = t_5; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0.clone();
x_7 = k_strata_kernel_definitions_expr_nodes_9ca76adc(a3.clone());
t_8 = k_std_str_trim_f3b21b62(a4);
t_9 = k_std_eq_str_3d2bf7a2_u(t_8, Arc::<str>::from(""));
if (t_9) != 0 {
t_10 = Arc::new(Vec::<Arc<str>>::new());
t_11 = __nm_cat(&*(a1.clone()), &*(Arc::<str>::from(": names no error code for more than one match")));
r_12 = { let mut __t = t_10; let __v = t_11; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
} else {
r_12 = Arc::new(Vec::<Arc<str>>::new());
}
t_13 = k_std_array_concat_2da9cacc_u(a7, r_12);
t_14 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_15 = __nm_blt(t_14, x_7.clone());
if (t_15) != 0 {
t_16 = Arc::new(Vec::<Arc<str>>::new());
t_17 = __nm_bdec(x_7);
t_18 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_19 = __nm_bdec(t_18);
t_20 = __nm_cat(&*(Arc::<str>::from(" nodes, more than the maximum of ")), &*(t_19));
t_21 = __nm_cat(&*(t_17), &*(t_20));
t_22 = __nm_cat(&*(Arc::<str>::from(": predicate has ")), &*(t_21));
t_23 = __nm_cat(&*(a1.clone()), &*(t_22));
r_24 = { let mut __t = t_16; let __v = t_23; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
} else {
r_24 = Arc::new(Vec::<Arc<str>>::new());
}
t_25 = k_std_array_concat_2da9cacc_u(t_13, r_24);
t_26 = v_6.f_2.clone();
t_27 = a0.f_1.clone();
t_28 = Tstrata_kernel_expr_TypeEnv { f_0: t_26, f_1: a5, f_2: a6, f_3: t_27 };
r_29 = k_strata_kernel_definitions_check_expr_f11bd369_u(t_25, a1, Arc::<str>::from("predicate"), a3, t_28, 1u8);
}
_ => {
__nm_trap();
}
}
}
return r_29;
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AutomationDef, mut a2: Arc<str>, mut a3: Tstrata_types_AutomationStep, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_12: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_18: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_19: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_20: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_21: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_22: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_24: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_25: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_27: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_28: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_29: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_33: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_34: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_35: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_36: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_37: u32 = 0u32;
let mut v_38: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_39: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_40: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_41: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_42: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_44: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_45: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut t_46: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_47: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_49: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut x_50: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut v_54: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_55: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_59: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_60: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_61: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut r_73: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
let mut t_76: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_77: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut t_81: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_82: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut t_83: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut t_84: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_85: u64 = 0u64;
let mut t_86: u64 = 0u64;
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: u8 = 0u8;
let mut r_91: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut v_92: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut r_93: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut x_94: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut v_101: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_103: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut x_104: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_105: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_106: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut r_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut r_129: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_130: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_131: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_134: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_135: u64 = 0u64;
let mut t_136: u64 = 0u64;
let mut t_138: u8 = 0u8;
let mut t_139: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: u8 = 0u8;
let mut t_142: u8 = 0u8;
let mut t_143: u8 = 0u8;
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut r_150: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_151: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_153: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
v_15 = __f4.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
v_19 = __f3.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
v_23 = __f3.clone();
v_24 = __f4.clone();
v_25 = __f5.clone();
v_26 = __f6.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_29 = __f0.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_30 = __f0.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
v_34 = __f3.clone();
v_35 = __f4.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
v_42 = __f3.clone();
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_153 = a5;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
t_45 = a1.f_2.clone();
t_46 = a0.f_12.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_49 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_47 = __f0.clone();
t_48 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_49 = k_std_map_get_086d788b_u(t_48, v_47, v_43.clone());
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
{ let __nm_s = x_50;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
t_51 = __nm_cat(&*(a2), &*(Arc::<str>::from(": unknown operation ")));
t_52 = v_43.f_0.clone();
t_53 = __nm_cat(&*(t_51), &*(t_52));
r_152 = { let mut __t = a5; let __v = t_53; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_54 = __f0.clone();
t_55 = v_54.f_3.clone();
t_56 = t_55.f_0.clone();
t_57 = ((t_56) ^ (1u8));
t_58 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_59 = t_55.f_1.clone();
t_60 = t_45.f_0.clone();
t_61 = k_std_set_inter_a80d9909_u(t_58, t_59, t_60);
t_62 = k_std_set_size_906a4d9b(t_61);
t_63 = Big::S(0i64);
t_64 = __nm_beq(t_62, t_63);
t_65 = ((t_57) & (t_64));
if (t_65) != 0 {
t_66 = __nm_cat(&*(a2.clone()), &*(Arc::<str>::from(": no run-as role of automation ")));
t_67 = a1.f_0.clone();
t_68 = t_67.f_0.clone();
t_69 = __nm_cat(&*(t_66), &*(t_68));
t_70 = __nm_cat(&*(t_69), &*(Arc::<str>::from(" may invoke operation ")));
t_71 = v_43.f_0.clone();
t_72 = __nm_cat(&*(t_70), &*(t_71));
r_73 = { let mut __t = a5; let __v = t_72; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_73 = a5;
}
x_74 = r_73;
t_75 = k_std_map_entries_4149ab7c(v_44.clone());
t_76 = x_74;
t_78 = 0u64;
t_79 = (t_75.len() as u64);
'l_L_80: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
t_77 = t_75[__nm_ix(t_78)].clone();
t_81 = v_54.f_2.clone();
t_82 = Tstd_Option_1c5f5630 { v: Arc::new(__nm_Tstd_Option_1c5f5630::C0) };
t_83 = t_82;
t_85 = 0u64;
t_86 = (t_81.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
t_84 = t_81[__nm_ix(t_85)].clone();
{ let __nm_s = t_83.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1c5f5630::C0 => {
t_88 = t_84.f_0.clone();
t_89 = t_77.f_0.clone();
t_90 = __nm_seq(&*(t_88), &*(t_89));
if (t_90) != 0 {
r_91 = Tstd_Option_1c5f5630 { v: Arc::new(__nm_Tstd_Option_1c5f5630::C1(t_84)) };
} else {
r_91 = Tstd_Option_1c5f5630 { v: Arc::new(__nm_Tstd_Option_1c5f5630::C0) };
}
r_93 = r_91;
}
__nm_Tstd_Option_1c5f5630::C1(__f0) => {
v_92 = __f0.clone();
r_93 = t_83;
}
_ => {
__nm_trap();
}
}
}
t_83 = r_93;
t_85 = (t_85).wrapping_add(1u64);
}
x_94 = t_83;
{ let __nm_s = x_94;
match &*__nm_s.v {
__nm_Tstd_Option_1c5f5630::C0 => {
t_95 = __nm_cat(&*(a2.clone()), &*(Arc::<str>::from(": operation ")));
t_96 = v_43.f_0.clone();
t_97 = __nm_cat(&*(t_95), &*(t_96));
t_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(" has no input ")));
t_99 = t_77.f_0.clone();
t_100 = __nm_cat(&*(t_98), &*(t_99));
r_130 = { let mut __t = t_76; let __v = t_100; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_1c5f5630::C1(__f0) => {
v_101 = __f0.clone();
t_102 = t_77.f_1.clone();
t_103 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(a4.clone());
x_104 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_102, t_103);
{ let __nm_s = x_104;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_105 = __f0.clone();
t_106 = v_101.f_1.clone();
t_107 = k_strata_kernel_definitions_shape_fits_821e5d4e_u(v_105.clone(), t_106);
t_108 = ((t_107) ^ (1u8));
if (t_108) != 0 {
t_109 = __nm_cat(&*(a2.clone()), &*(Arc::<str>::from(": input ")));
t_110 = t_77.f_0.clone();
t_111 = __nm_cat(&*(t_109), &*(t_110));
t_112 = __nm_cat(&*(t_111), &*(Arc::<str>::from(" is ")));
t_113 = k_strata_kernel_debug_types_Shape_d236c0b5(v_105);
t_114 = __nm_cat(&*(t_112), &*(t_113));
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(", but operation ")));
t_116 = v_43.f_0.clone();
t_117 = __nm_cat(&*(t_115), &*(t_116));
t_118 = __nm_cat(&*(t_117), &*(Arc::<str>::from(" expects ")));
t_119 = v_101.f_1.clone();
t_120 = k_strata_kernel_types_FieldType_name_f8696b0f(t_119);
t_121 = __nm_cat(&*(t_118), &*(t_120));
r_122 = { let mut __t = t_76; let __v = t_121; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_122 = t_76;
}
r_129 = r_122;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_123 = __f0.clone();
t_124 = __nm_cat(&*(a2.clone()), &*(Arc::<str>::from(": input ")));
t_125 = t_77.f_0.clone();
t_126 = __nm_cat(&*(t_124), &*(t_125));
t_127 = __nm_cat(&*(t_126), &*(Arc::<str>::from(": ")));
t_128 = __nm_cat(&*(t_127), &*(v_123));
r_129 = { let mut __t = t_76; let __v = t_128; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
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
t_76 = r_130;
t_78 = (t_78).wrapping_add(1u64);
}
x_131 = t_76;
t_132 = v_54.f_2.clone();
t_133 = x_131;
t_135 = 0u64;
t_136 = (t_132.len() as u64);
'l_L_137: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
if ((((t_135) >= (t_136)) as u8)) != 0 {
break 'l_L_137;
} else {
}
t_134 = t_132[__nm_ix(t_135)].clone();
t_138 = t_134.f_2.clone();
t_139 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_140 = t_134.f_0.clone();
t_141 = k_std_map_has_5e05b866_u(t_139, v_44.clone(), t_140);
t_142 = ((t_141) ^ (1u8));
t_143 = ((t_138) & (t_142));
if (t_143) != 0 {
t_144 = __nm_cat(&*(a2.clone()), &*(Arc::<str>::from(": operation ")));
t_145 = v_43.f_0.clone();
t_146 = __nm_cat(&*(t_144), &*(t_145));
t_147 = __nm_cat(&*(t_146), &*(Arc::<str>::from(" needs the input ")));
t_148 = t_134.f_0.clone();
t_149 = __nm_cat(&*(t_147), &*(t_148));
r_150 = { let mut __t = t_133; let __v = t_149; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_150 = t_133;
}
t_133 = r_150;
t_135 = (t_135).wrapping_add(1u64);
}
x_151 = t_133;
r_152 = x_151;
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
return r_153;
}

pub fn k_strata_kernel_definitions_is_param_name_3394175b(mut a0: Arc<str>) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u32 = 0u32;
let mut t_5: u8 = 0u8;
let mut t_13: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
t_0 = k_std_str_char_len_96e96389(a0.clone());
t_1 = Big::S(1i64);
t_2 = __nm_blt(t_0, t_1);
if (t_2) != 0 {
r_15 = 0u8;
} else {
t_3 = Big::S(0i64);
t_4 = k_std_str_char_at_1cb2f1fd_u(a0.clone(), t_3);
t_5 = k_std_char_is_ascii_lower_bf9a6c9e(t_4);
if (t_5) != 0 {
t_13 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_definitions_is_param_name_3394175b_l_6(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_14 = k_std_str_all_chars_2cab6ee1_u(a0, t_13);
} else {
r_14 = 0u8;
}
r_15 = r_14;
}
return r_15;
}

pub fn k_strata_kernel_definitions_is_param_name_3394175b_l_6(mut a0: u32) -> u8 {
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
t_7 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_7) != 0 {
r_12 = 1u8;
} else {
t_8 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_8) != 0 {
r_11 = 1u8;
} else {
t_9 = k_std_char_code_b1b749bb(a0);
t_10 = Big::S(95i64);
r_11 = __nm_beq(t_9, t_10);
}
r_12 = r_11;
}
return r_12;
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerUnit) -> Tstrata_kernel_definitions_ReferenceCheck {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut r_4: u8 = 0u8;
let mut x_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_3 = v_1.f_0.clone();
r_4 = k_std_map_has_cccebae6_u(t_2, t_3, a1.clone());
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = ((x_5) ^ (1u8));
if (t_6) != 0 {
t_7 = a1.f_0.clone();
t_8 = __nm_cat(&*(Arc::<str>::from("names ledger unit ")), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(", which the tenant does not declare")));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
} else {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(r_10)) };
}

pub fn k_strata_kernel_definitions_object_fields_e3479ef6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_32c06dab) -> Tstd_Tuple2_bec4c5af {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_5: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_5 = Tstd_Tuple2_bec4c5af { f_0: a2, f_1: 0u8 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_2.clone();
r_5 = Tstd_Tuple2_bec4c5af { f_0: t_4, f_1: 1u8 };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e(mut a0: Tstrata_types_TenantOperationDef) -> Tstd_Tuple2_6f51de83 {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_3: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_4: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_5: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_6: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_13: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_14: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_15: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_19: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_20: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_21: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_22: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_27: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_28: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_31: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_32: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut v_35: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_42: Arc<str> = Arc::<str>::from("");
let mut v_43: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Arc<str> = Arc::<str>::from("");
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut v_48: Arc<str> = Arc::<str>::from("");
let mut v_49: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut v_52: Arc<str> = Arc::<str>::from("");
let mut v_53: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_54: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_55: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_56: Arc<str> = Arc::<str>::from("");
let mut v_57: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_58: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_60: Tstd_Option_28706086 = Tstd_Option_28706086::__nm_zero();
let mut x_61: Tstd_Option_28706086 = Tstd_Option_28706086::__nm_zero();
let mut v_62: Arc<str> = Arc::<str>::from("");
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_65: Arc<str> = Arc::<str>::from("");
let mut v_66: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_72: Arc<str> = Arc::<str>::from("");
let mut v_73: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_74: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_75: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_77: Arc<str> = Arc::<str>::from("");
let mut v_78: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_79: Arc<str> = Arc::<str>::from("");
let mut v_80: Arc<str> = Arc::<str>::from("");
let mut v_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut v_84: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut v_86: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut v_88: Arc<str> = Arc::<str>::from("");
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Arc<str> = Arc::<str>::from("");
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Arc<str> = Arc::<str>::from("");
let mut v_96: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_97: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_98: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_99: Arc<str> = Arc::<str>::from("");
let mut v_100: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_101: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_103: u8 = 0u8;
let mut x_104: u8 = 0u8;
let mut v_105: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut t_110: Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_33a57399| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>);
let mut t_111: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_112: u8 = 0u8;
let mut t_113: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut r_114: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut x_116: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_117: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_118: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut r_120: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_121: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = a0.f_6.clone();
t_1 = k_strata_kernel_definitions_all_steps_a0492d2e(t_0);
t_2 = Arc::new(Vec::<Tstd_Tuple2_33a57399>::new());
t_3 = k_std_set_empty_f00da84b();
t_4 = Tstd_Tuple2_6f51de83 { f_0: t_2, f_1: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.definitions.operation_powers");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_1[__nm_ix(t_7)].clone();
{ let __nm_s = t_6.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
t_13 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
t_14 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_11)) };
t_15 = Tstd_Tuple2_33a57399 { f_0: t_13, f_1: t_14 };
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_15)) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
v_19 = __f3.clone();
t_20 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
t_21 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_17)) };
t_22 = Tstd_Tuple2_33a57399 { f_0: t_20, f_1: t_21 };
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_22)) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
t_26 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
t_27 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_24)) };
t_28 = Tstd_Tuple2_33a57399 { f_0: t_26, f_1: t_27 };
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_28)) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
v_33 = __f4.clone();
v_34 = __f5.clone();
v_35 = __f6.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
v_39 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
v_43 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
v_50 = __f2.clone();
v_51 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
v_54 = __f2.clone();
v_55 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
v_58 = __f2.clone();
v_59 = __f3.clone();
r_60 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
v_68 = __f3.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
v_71 = __f2.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
v_75 = __f3.clone();
v_76 = __f4.clone();
v_77 = __f5.clone();
v_78 = __f6.clone();
r_103 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
v_82 = __f3.clone();
r_103 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
v_86 = __f3.clone();
r_103 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
v_89 = __f2.clone();
v_90 = __f3.clone();
r_103 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
v_93 = __f2.clone();
v_94 = __f3.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
v_97 = __f2.clone();
v_98 = __f3.clone();
r_103 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
v_102 = __f3.clone();
r_103 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_104 = r_103;
{ let __nm_s = x_61;
match &*__nm_s.v {
__nm_Tstd_Option_28706086::C0 => {
r_115 = t_5.f_0.clone();
}
__nm_Tstd_Option_28706086::C1(__f0) => {
v_105 = __f0.clone();
t_110 = { let __c0 = v_105.clone(); (Arc::new(move |_a0: Tstd_Tuple2_33a57399| -> u8 { k_strata_kernel_definitions_operation_powe_04f6f68e_l_106(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>) };
t_111 = t_5.f_0.clone();
t_112 = k_std_array_any_91142356_u(t_110, t_111);
if (t_112) != 0 {
r_114 = t_5.f_0.clone();
} else {
t_113 = t_5.f_0.clone();
r_114 = { let mut __t = t_113; let __v = v_105; __nm_push("strata.kernel.definitions.operation_powers", &mut __t, __v); __t };
}
r_115 = r_114;
}
_ => {
__nm_trap();
}
}
}
x_116 = r_115;
if (x_104) != 0 {
t_117 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_118 = t_5.f_1.clone();
t_119 = k_strata_kernel_definitions_LEDGER_POST_63c785e9(0u8);
r_120 = k_std_set_insert_9d1a40e7_u(t_117, t_118, t_119);
} else {
r_120 = t_5.f_1.clone();
}
x_121 = r_120;
t_5 = Tstd_Tuple2_6f51de83 { f_0: x_116, f_1: x_121 };
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_l_106(mut cp_109: Tstd_Tuple2_33a57399, mut a0: Tstd_Tuple2_33a57399) -> u8 {
let mut t_107: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>);
let mut t_108: Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>> = (Arc::new(|_p0: Tstrata_types_Resource| -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>);
t_107 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> u8> { k_strata_types_Action_eq_8bce0108(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>) };
t_108 = { (Arc::new(move |_a0: Tstrata_types_Resource| -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> { k_strata_types_Resource_eq_ea274497(_a0) }) as Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>) };
return k_std_Tuple2_eq_7298701e_u(t_107, t_108, a0, cp_109);
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_1: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut x_3: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_10: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut x_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Big = Big::default();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Big = Big::default();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut r_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_72: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut x_73: Big = Big::default();
let mut t_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_76: u64 = 0u64;
let mut t_77: u64 = 0u64;
let mut v_79: Arc<str> = Arc::<str>::from("");
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_82: Arc<str> = Arc::<str>::from("");
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_86: Arc<str> = Arc::<str>::from("");
let mut v_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_89: Arc<str> = Arc::<str>::from("");
let mut v_90: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_91: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_92: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_96: Arc<str> = Arc::<str>::from("");
let mut v_97: Arc<str> = Arc::<str>::from("");
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_99: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_145: u8 = 0u8;
let mut t_146: u8 = 0u8;
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut r_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_153: Arc<str> = Arc::<str>::from("");
let mut v_154: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_155: Arc<str> = Arc::<str>::from("");
let mut v_156: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_157: Arc<str> = Arc::<str>::from("");
let mut v_158: Arc<str> = Arc::<str>::from("");
let mut v_159: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_160: Arc<str> = Arc::<str>::from("");
let mut t_205: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_206: u8 = 0u8;
let mut t_207: u8 = 0u8;
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut r_213: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_214: Arc<str> = Arc::<str>::from("");
let mut v_215: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_216: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_217: Arc<str> = Arc::<str>::from("");
let mut v_218: Arc<str> = Arc::<str>::from("");
let mut v_219: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_220: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_221: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_222: Arc<str> = Arc::<str>::from("");
let mut v_223: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_224: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_225: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_226: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_227: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_228: Big = Big::default();
let mut t_229: u8 = 0u8;
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Big = Big::default();
let mut t_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
let mut r_237: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_238: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_239: u8 = 0u8;
let mut t_240: u8 = 0u8;
let mut t_241: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_242: Big = Big::default();
let mut t_243: Big = Big::default();
let mut t_244: u8 = 0u8;
let mut t_245: u8 = 0u8;
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut r_247: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_248: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_249: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_250: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_251: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_252: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_253: u64 = 0u64;
let mut t_254: u64 = 0u64;
let mut t_256: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_257: u8 = 0u8;
let mut t_258: u8 = 0u8;
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut r_262: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_263: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_264: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_265: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_266: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_267: u64 = 0u64;
let mut t_268: u64 = 0u64;
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: u8 = 0u8;
let mut t_272: u8 = 0u8;
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: Arc<str> = Arc::<str>::from("");
let mut t_276: Arc<str> = Arc::<str>::from("");
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut r_278: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_279: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_280: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_281: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_282: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_283: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_284: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_285: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_286: u8 = 0u8;
let mut t_287: u8 = 0u8;
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut r_295: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_296: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_297: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_298: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_300: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>>);
let mut t_301: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_302: u64 = 0u64;
let mut t_303: u64 = 0u64;
let mut x_305: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_306: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_307: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: u64 = 0u64;
let mut t_310: u64 = 0u64;
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Arc<str> = Arc::<str>::from("");
let mut x_315: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_316: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_318: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_319: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_320: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_321: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut t_322: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_323: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_324: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_325: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_326: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_327: u8 = 0u8;
let mut t_328: u8 = 0u8;
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_331: Arc<str> = Arc::<str>::from("");
let mut t_332: Arc<str> = Arc::<str>::from("");
let mut r_333: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_334: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_348: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>);
let mut t_349: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_350: u8 = 0u8;
let mut t_351: u8 = 0u8;
let mut t_352: Arc<str> = Arc::<str>::from("");
let mut t_353: Arc<str> = Arc::<str>::from("");
let mut t_354: Arc<str> = Arc::<str>::from("");
let mut t_355: Arc<str> = Arc::<str>::from("");
let mut t_356: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_357: Arc<str> = Arc::<str>::from("");
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut r_359: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_360: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_361: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_362: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_363: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_364: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_365: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Arc<str> = Arc::<str>::from("");
let mut t_369: Arc<str> = Arc::<str>::from("");
let mut t_370: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Arc<str> = Arc::<str>::from("");
let mut v_373: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_374: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_375: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_376: u8 = 0u8;
let mut t_377: Arc<str> = Arc::<str>::from("");
let mut t_378: Arc<str> = Arc::<str>::from("");
let mut t_379: Arc<str> = Arc::<str>::from("");
let mut t_380: Arc<str> = Arc::<str>::from("");
let mut t_381: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_382: Arc<str> = Arc::<str>::from("");
let mut t_383: Arc<str> = Arc::<str>::from("");
let mut t_384: Arc<str> = Arc::<str>::from("");
let mut r_385: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_386: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_387: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_388: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_389: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_390: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut x_391: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut x_392: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_393: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_394: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_395: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_396: Tstrata_types_TenantOperationCondition = Tstrata_types_TenantOperationCondition::__nm_zero();
let mut t_397: u64 = 0u64;
let mut t_398: u64 = 0u64;
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut x_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Arc<str> = Arc::<str>::from("");
let mut t_404: u8 = 0u8;
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut r_408: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_409: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_410: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_411: Big = Big::default();
let mut t_412: Big = Big::default();
let mut t_413: u8 = 0u8;
let mut t_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Arc<str> = Arc::<str>::from("");
let mut t_416: Arc<str> = Arc::<str>::from("");
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Arc<str> = Arc::<str>::from("");
let mut t_420: Big = Big::default();
let mut t_421: Arc<str> = Arc::<str>::from("");
let mut t_422: Arc<str> = Arc::<str>::from("");
let mut r_423: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_424: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_425: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_426: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_427: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_428: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_429: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
let mut t_431: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<str>>);
let mut t_432: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_433: u64 = 0u64;
let mut t_434: u64 = 0u64;
let mut x_436: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_437: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_438: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_439: Arc<str> = Arc::<str>::from("");
let mut t_440: u64 = 0u64;
let mut t_441: u64 = 0u64;
let mut t_443: Arc<str> = Arc::<str>::from("");
let mut t_444: Arc<str> = Arc::<str>::from("");
let mut t_445: Arc<str> = Arc::<str>::from("");
let mut x_446: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_447: Tstrata_kernel_definitions_StepCheck = Tstrata_kernel_definitions_StepCheck::__nm_zero();
let mut t_448: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_449: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_450: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut x_451: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_453: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>>);
let mut t_454: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_455: u64 = 0u64;
let mut t_456: u64 = 0u64;
let mut x_458: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_459: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_460: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_461: Arc<str> = Arc::<str>::from("");
let mut t_462: u64 = 0u64;
let mut t_463: u64 = 0u64;
let mut t_465: Arc<str> = Arc::<str>::from("");
let mut t_466: Arc<str> = Arc::<str>::from("");
let mut t_467: Arc<str> = Arc::<str>::from("");
let mut x_468: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_469: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_470: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_471: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_472: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_473: Arc<str> = Arc::<str>::from("");
let mut t_474: u64 = 0u64;
let mut t_475: u64 = 0u64;
let mut t_477: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_478: Arc<str> = Arc::<str>::from("");
let mut t_479: Arc<str> = Arc::<str>::from("");
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut r_481: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_482: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_12.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_TenantOperationDef>::new());
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_bea09c15(v_1);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = a2;
t_6 = 0u64;
t_7 = (x_3.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = x_3[__nm_ix(t_6)].clone();
t_9 = t_5.f_3.clone();
t_10 = t_5.f_0.clone();
t_11 = t_10.f_0.clone();
x_12 = __nm_cat(&*(Arc::<str>::from("operation ")), &*(t_11));
t_13 = t_5.f_6.clone();
x_14 = k_strata_kernel_definitions_all_steps_a0492d2e(t_13);
t_15 = k_strata_kernel_limits_MAX_OPERATION_STEPS_e9265882(0u8);
t_16 = __nm_bofu((((x_14.len() as u64)) as u128));
t_17 = __nm_blt(t_15, t_16);
if (t_17) != 0 {
t_18 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": ")));
t_19 = __nm_bofu((((x_14.len() as u64)) as u128));
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(&*(t_18), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" steps is more than the maximum of ")));
t_23 = k_strata_kernel_limits_MAX_OPERATION_STEPS_e9265882(0u8);
t_24 = __nm_bdec(t_23);
t_25 = __nm_cat(&*(t_22), &*(t_24));
r_26 = { let mut __t = t_4; let __v = t_25; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_26 = t_4;
}
x_27 = r_26;
t_71 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_28(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_72 = k_std_array_filter_9b510815_u(t_71, x_14.clone());
x_73 = __nm_bofu((((t_72.len() as u64)) as u128));
t_74 = x_27;
t_76 = 0u64;
t_77 = (x_14.len() as u64);
'l_L_78: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_76) >= (t_77)) as u8)) != 0 {
break 'l_L_78;
} else {
}
t_75 = x_14[__nm_ix(t_76)].clone();
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
r_226 = t_74;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
v_84 = __f2.clone();
v_85 = __f3.clone();
r_226 = t_74;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
v_88 = __f2.clone();
r_226 = t_74;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
v_91 = __f2.clone();
v_92 = __f3.clone();
v_93 = __f4.clone();
v_94 = __f5.clone();
v_95 = __f6.clone();
r_226 = t_74;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
v_98 = __f2.clone();
v_99 = __f3.clone();
t_144 = { let __c0 = v_97.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_100(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_145 = k_std_array_any_ffc70134_u(t_144, x_14.clone());
t_146 = ((t_145) ^ (1u8));
if (t_146) != 0 {
t_147 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(".")));
t_148 = __nm_cat(&*(t_147), &*(v_96));
t_149 = __nm_cat(&*(t_148), &*(Arc::<str>::from(": reverses ")));
t_150 = __nm_cat(&*(t_149), &*(v_97));
t_151 = __nm_cat(&*(t_150), &*(Arc::<str>::from(", which is no posting step of the operation")));
r_152 = { let mut __t = t_74; let __v = t_151; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_152 = t_74;
}
r_226 = r_152;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_153 = __f0.clone();
v_154 = __f1.clone();
v_155 = __f2.clone();
v_156 = __f3.clone();
r_226 = t_74;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_157 = __f0.clone();
v_158 = __f1.clone();
v_159 = __f2.clone();
v_160 = __f3.clone();
t_205 = { let __c0 = v_158.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_161(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_206 = k_std_array_any_ffc70134_u(t_205, x_14.clone());
t_207 = ((t_206) ^ (1u8));
if (t_207) != 0 {
t_208 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(".")));
t_209 = __nm_cat(&*(t_208), &*(v_157));
t_210 = __nm_cat(&*(t_209), &*(Arc::<str>::from(": reverses ")));
t_211 = __nm_cat(&*(t_210), &*(v_158));
t_212 = __nm_cat(&*(t_211), &*(Arc::<str>::from(", which is no post-ledger-transaction step of the operation")));
r_213 = { let mut __t = t_74; let __v = t_212; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_213 = t_74;
}
r_226 = r_213;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_214 = __f0.clone();
v_215 = __f1.clone();
v_216 = __f2.clone();
v_217 = __f3.clone();
r_226 = t_74;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_218 = __f0.clone();
v_219 = __f1.clone();
v_220 = __f2.clone();
v_221 = __f3.clone();
r_226 = t_74;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_222 = __f0.clone();
v_223 = __f1.clone();
v_224 = __f2.clone();
v_225 = __f3.clone();
r_226 = t_74;
}
_ => {
__nm_trap();
}
}
}
t_74 = r_226;
t_76 = (t_76).wrapping_add(1u64);
}
x_227 = t_74;
t_228 = k_strata_kernel_limits_MAX_OPERATION_POSTI_9cef5e1b(0u8);
t_229 = __nm_blt(t_228, x_73.clone());
if (t_229) != 0 {
t_230 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": ")));
t_231 = __nm_bdec(x_73);
t_232 = __nm_cat(&*(t_230), &*(t_231));
t_233 = __nm_cat(&*(t_232), &*(Arc::<str>::from(" posting steps is more than the maximum of ")));
t_234 = k_strata_kernel_limits_MAX_OPERATION_POSTI_9cef5e1b(0u8);
t_235 = __nm_bdec(t_234);
t_236 = __nm_cat(&*(t_233), &*(t_235));
r_237 = { let mut __t = x_227; let __v = t_236; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_237 = x_227;
}
x_238 = r_237;
t_239 = t_9.f_0.clone();
t_240 = ((t_239) ^ (1u8));
t_241 = t_9.f_1.clone();
t_242 = k_std_set_size_906a4d9b(t_241);
t_243 = Big::S(0i64);
t_244 = __nm_beq(t_242, t_243);
t_245 = ((t_240) & (t_244));
if (t_245) != 0 {
t_246 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": names no invoker")));
r_247 = { let mut __t = x_238; let __v = t_246; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_247 = x_238;
}
x_248 = r_247;
t_249 = t_9.f_1.clone();
t_250 = k_std_set_elements_7ed4fff1(t_249);
t_251 = x_248;
t_253 = 0u64;
t_254 = (t_250.len() as u64);
'l_L_255: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_253) >= (t_254)) as u8)) != 0 {
break 'l_L_255;
} else {
}
t_252 = t_250[__nm_ix(t_253)].clone();
t_256 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_257 = k_std_set_has_4580e789_u(t_256, a1.clone(), t_252.clone());
t_258 = ((t_257) ^ (1u8));
if (t_258) != 0 {
t_259 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": unknown role ")));
t_260 = t_252.f_0.clone();
t_261 = __nm_cat(&*(t_259), &*(t_260));
r_262 = { let mut __t = t_251; let __v = t_261; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_262 = t_251;
}
t_251 = r_262;
t_253 = (t_253).wrapping_add(1u64);
}
x_263 = t_251;
t_264 = t_5.f_2.clone();
t_265 = x_263;
t_267 = 0u64;
t_268 = (t_264.len() as u64);
'l_L_269: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_267) >= (t_268)) as u8)) != 0 {
break 'l_L_269;
} else {
}
t_266 = t_264[__nm_ix(t_267)].clone();
t_270 = t_266.f_0.clone();
t_271 = k_strata_kernel_definitions_is_param_name_3394175b(t_270);
t_272 = ((t_271) ^ (1u8));
if (t_272) != 0 {
t_273 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": input ")));
t_274 = t_266.f_0.clone();
t_275 = k_strata_kernel_debug_str_366768f8(t_274);
t_276 = __nm_cat(&*(t_273), &*(t_275));
t_277 = __nm_cat(&*(t_276), &*(Arc::<str>::from(" is not a name")));
r_278 = { let mut __t = t_265; let __v = t_277; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_278 = t_265;
}
x_279 = r_278;
t_280 = t_266.f_1.clone();
t_281 = k_strata_kernel_types_FieldType_ref_target_01044950(t_280);
{ let __nm_s = t_281;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_296 = x_279;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_282 = __f0.clone();
t_283 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_284 = a0.f_1.clone();
t_285 = v_282.f_0.clone();
t_286 = k_std_map_has_603daa88_u(t_283, t_284, t_285);
t_287 = ((t_286) ^ (1u8));
if (t_287) != 0 {
t_288 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": input ")));
t_289 = t_266.f_0.clone();
t_290 = __nm_cat(&*(t_288), &*(t_289));
t_291 = __nm_cat(&*(t_290), &*(Arc::<str>::from(" refers to unknown object type ")));
t_292 = v_282.f_0.clone();
t_293 = t_292.f_0.clone();
t_294 = __nm_cat(&*(t_291), &*(t_293));
r_295 = { let mut __t = x_279; let __v = t_294; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_295 = x_279;
}
r_296 = r_295;
}
_ => {
__nm_trap();
}
}
}
t_265 = r_296;
t_267 = (t_267).wrapping_add(1u64);
}
x_297 = t_265;
t_298 = t_5.f_2.clone();
t_300 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<str> { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_299(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<str>>) };
t_301 = Arc::new(Vec::<Arc<str>>::new());
t_302 = 0u64;
t_303 = (t_298.len() as u64);
'l_L_304: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_302) >= (t_303)) as u8)) != 0 {
break 'l_L_304;
} else {
}
{ let __v = (&*(t_300.clone()))(t_298[__nm_ix(t_302)].clone()); __nm_push("strata.kernel.definitions.operation_problems", &mut t_301, __v); }
t_302 = (t_302).wrapping_add(1u64);
}
x_305 = t_301;
t_306 = k_strata_kernel_definitions_repeated_65409d39(x_305.clone());
t_307 = x_297;
t_309 = 0u64;
t_310 = (t_306.len() as u64);
'l_L_311: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_309) >= (t_310)) as u8)) != 0 {
break 'l_L_311;
} else {
}
t_308 = t_306[__nm_ix(t_309)].clone();
t_312 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": input ")));
t_313 = __nm_cat(&*(t_312), &*(t_308));
t_314 = __nm_cat(&*(t_313), &*(Arc::<str>::from(" is declared twice")));
{ let __v = t_314; __nm_push("strata.kernel.definitions.operation_problems", &mut t_307, __v); }
t_309 = (t_309).wrapping_add(1u64);
}
x_315 = t_307;
t_316 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_318 = { (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_317(_a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_319 = k_std_array_filter_f106dbf4_u(t_318, x_305);
x_320 = k_std_set_of_array_7ceb5b19_u(t_316, t_319);
t_321 = t_5.f_4.clone();
{ let __nm_s = t_321;
match &*__nm_s.v {
__nm_Tstd_Option_36a743c9::C0 => {
t_322 = k_std_map_empty_709d5aea();
r_390 = Tstd_Tuple2_4f77ba47 { f_0: t_322, f_1: x_315 };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_323 = __f0.clone();
t_324 = v_323.f_0.clone();
t_325 = k_std_map_empty_709d5aea();
x_326 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), t_324, t_325);
t_327 = x_326.f_1.clone();
t_328 = ((t_327) ^ (1u8));
if (t_328) != 0 {
t_329 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": unknown subject object type ")));
t_330 = v_323.f_0.clone();
t_331 = t_330.f_0.clone();
t_332 = __nm_cat(&*(t_329), &*(t_331));
r_333 = { let mut __t = x_315; let __v = t_332; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_333 = x_315;
}
x_334 = r_333;
t_348 = { let __c0 = v_323.f_1.clone(); let __c1 = v_323.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_335(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>) };
t_349 = t_5.f_2.clone();
t_350 = k_std_array_any_294fa619_u(t_348, t_349);
t_351 = ((t_350) ^ (1u8));
if (t_351) != 0 {
t_352 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": subject input ")));
t_353 = v_323.f_1.clone();
t_354 = __nm_cat(&*(t_352), &*(t_353));
t_355 = __nm_cat(&*(t_354), &*(Arc::<str>::from(" is not a reference to ")));
t_356 = v_323.f_0.clone();
t_357 = t_356.f_0.clone();
t_358 = __nm_cat(&*(t_355), &*(t_357));
r_359 = { let mut __t = x_334; let __v = t_358; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_359 = x_334;
}
x_360 = r_359;
t_361 = v_323.f_2.clone();
{ let __nm_s = t_361;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_387 = x_360;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_362 = __f0.clone();
t_363 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_364 = x_326.f_0.clone();
t_365 = k_std_map_get_57f6cd71_u(t_363, t_364, v_362.clone());
{ let __nm_s = t_365;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_366 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": self-action field ")));
t_367 = v_362.f_0.clone();
t_368 = __nm_cat(&*(t_366), &*(t_367));
t_369 = __nm_cat(&*(t_368), &*(Arc::<str>::from(" is not a field of ")));
t_370 = v_323.f_0.clone();
t_371 = t_370.f_0.clone();
t_372 = __nm_cat(&*(t_369), &*(t_371));
r_386 = { let mut __t = x_360; let __v = t_372; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_373 = __f0.clone();
t_374 = v_373.f_2.clone();
t_375 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_376 = k_strata_types_FieldType_eq_ed28b960_u(t_374, t_375);
if (t_376) != 0 {
r_385 = x_360;
} else {
t_377 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": self-action field ")));
t_378 = v_362.f_0.clone();
t_379 = __nm_cat(&*(t_377), &*(t_378));
t_380 = __nm_cat(&*(t_379), &*(Arc::<str>::from(" of ")));
t_381 = v_323.f_0.clone();
t_382 = t_381.f_0.clone();
t_383 = __nm_cat(&*(t_380), &*(t_382));
t_384 = __nm_cat(&*(t_383), &*(Arc::<str>::from(" is not text")));
r_385 = { let mut __t = x_360; let __v = t_384; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
r_386 = r_385;
}
_ => {
__nm_trap();
}
}
}
r_387 = r_386;
}
_ => {
__nm_trap();
}
}
}
x_388 = r_387;
t_389 = x_326.f_0.clone();
r_390 = Tstd_Tuple2_4f77ba47 { f_0: t_389, f_1: x_388 };
}
_ => {
__nm_trap();
}
}
}
x_391 = r_390;
x_392 = x_391.f_0.clone();
x_393 = x_391.f_1.clone();
t_394 = t_5.f_5.clone();
t_395 = x_393;
t_397 = 0u64;
t_398 = (t_394.len() as u64);
'l_L_399: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_397) >= (t_398)) as u8)) != 0 {
break 'l_L_399;
} else {
}
t_396 = t_394[__nm_ix(t_397)].clone();
t_400 = t_396.f_0.clone();
x_401 = __nm_cat(&*(Arc::<str>::from("condition ")), &*(t_400));
t_402 = t_396.f_2.clone();
t_403 = k_std_str_trim_f3b21b62(t_402);
t_404 = __nm_seq(&*(t_403), &*(Arc::<str>::from("")));
if (t_404) != 0 {
t_405 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": ")));
t_406 = __nm_cat(&*(t_405), &*(x_401.clone()));
t_407 = __nm_cat(&*(t_406), &*(Arc::<str>::from(" names no error code")));
r_408 = { let mut __t = t_395; let __v = t_407; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_408 = t_395;
}
x_409 = r_408;
t_410 = t_396.f_1.clone();
x_411 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_410);
t_412 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_413 = __nm_blt(t_412, x_411.clone());
if (t_413) != 0 {
t_414 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": ")));
t_415 = __nm_cat(&*(t_414), &*(x_401.clone()));
t_416 = __nm_cat(&*(t_415), &*(Arc::<str>::from(" has ")));
t_417 = __nm_bdec(x_411);
t_418 = __nm_cat(&*(t_416), &*(t_417));
t_419 = __nm_cat(&*(t_418), &*(Arc::<str>::from(" nodes, more than the maximum of ")));
t_420 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_421 = __nm_bdec(t_420);
t_422 = __nm_cat(&*(t_419), &*(t_421));
r_423 = { let mut __t = x_409; let __v = t_422; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_423 = x_409;
}
x_424 = r_423;
t_425 = t_396.f_1.clone();
t_426 = a0.f_1.clone();
t_427 = Tstrata_kernel_expr_TypeEnv { f_0: x_392.clone(), f_1: x_320.clone(), f_2: a1.clone(), f_3: t_426 };
t_395 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_424, x_12.clone(), x_401, t_425, t_427, 1u8);
t_397 = (t_397).wrapping_add(1u64);
}
x_428 = t_395;
t_429 = t_5.f_5.clone();
t_431 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Arc<str> { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_430(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<str>>) };
t_432 = Arc::new(Vec::<Arc<str>>::new());
t_433 = 0u64;
t_434 = (t_429.len() as u64);
'l_L_435: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_433) >= (t_434)) as u8)) != 0 {
break 'l_L_435;
} else {
}
{ let __v = (&*(t_431.clone()))(t_429[__nm_ix(t_433)].clone()); __nm_push("strata.kernel.definitions.operation_problems", &mut t_432, __v); }
t_433 = (t_433).wrapping_add(1u64);
}
x_436 = t_432;
t_437 = k_strata_kernel_definitions_repeated_65409d39(x_436);
t_438 = x_428;
t_440 = 0u64;
t_441 = (t_437.len() as u64);
'l_L_442: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_440) >= (t_441)) as u8)) != 0 {
break 'l_L_442;
} else {
}
t_439 = t_437[__nm_ix(t_440)].clone();
t_443 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": condition ")));
t_444 = __nm_cat(&*(t_443), &*(t_439));
t_445 = __nm_cat(&*(t_444), &*(Arc::<str>::from(" is declared twice")));
{ let __v = t_445; __nm_push("strata.kernel.definitions.operation_problems", &mut t_438, __v); }
t_440 = (t_440).wrapping_add(1u64);
}
x_446 = t_438;
t_447 = Tstrata_kernel_definitions_StepCheck { f_0: a0.clone(), f_1: a1.clone(), f_2: x_392, f_3: x_12.clone(), f_4: x_320.clone() };
t_448 = t_5.f_6.clone();
t_449 = k_std_set_empty_f00da84b();
t_450 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(t_447, t_448, x_320, t_449, x_446);
x_451 = t_450.f_2.clone();
t_453 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<str> { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_452(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<str>>) };
t_454 = Arc::new(Vec::<Arc<str>>::new());
t_455 = 0u64;
t_456 = (x_14.len() as u64);
'l_L_457: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_455) >= (t_456)) as u8)) != 0 {
break 'l_L_457;
} else {
}
{ let __v = (&*(t_453.clone()))(x_14[__nm_ix(t_455)].clone()); __nm_push("strata.kernel.definitions.operation_problems", &mut t_454, __v); }
t_455 = (t_455).wrapping_add(1u64);
}
x_458 = t_454;
t_459 = k_strata_kernel_definitions_repeated_65409d39(x_458);
t_460 = x_451;
t_462 = 0u64;
t_463 = (t_459.len() as u64);
'l_L_464: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_462) >= (t_463)) as u8)) != 0 {
break 'l_L_464;
} else {
}
t_461 = t_459[__nm_ix(t_462)].clone();
t_465 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": step ")));
t_466 = __nm_cat(&*(t_465), &*(t_461));
t_467 = __nm_cat(&*(t_466), &*(Arc::<str>::from(" is declared twice")));
{ let __v = t_467; __nm_push("strata.kernel.definitions.operation_problems", &mut t_460, __v); }
t_462 = (t_462).wrapping_add(1u64);
}
x_468 = t_460;
t_469 = k_strata_kernel_definitions_operation_powe_04f6f68e(t_5);
t_470 = t_469.f_1.clone();
t_471 = k_std_set_elements_d9bfcab4(t_470);
t_472 = x_468;
t_474 = 0u64;
t_475 = (t_471.len() as u64);
'l_L_476: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_474) >= (t_475)) as u8)) != 0 {
break 'l_L_476;
} else {
}
t_473 = t_471[__nm_ix(t_474)].clone();
t_477 = k_strata_kernel_definitions_capability_ref_7266ebaf_u(a0.clone(), t_473);
{ let __nm_s = t_477;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_481 = t_472;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_478 = __f0.clone();
t_479 = __nm_cat(&*(x_12.clone()), &*(Arc::<str>::from(": ")));
t_480 = __nm_cat(&*(t_479), &*(v_478));
r_481 = { let mut __t = t_472; let __v = t_480; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_472 = r_481;
t_474 = (t_474).wrapping_add(1u64);
}
x_482 = t_472;
t_4 = x_482;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_100(mut cp_118: Arc<str>, mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_101: Arc<str> = Arc::<str>::from("");
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_103: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_104: Arc<str> = Arc::<str>::from("");
let mut v_105: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_108: Arc<str> = Arc::<str>::from("");
let mut v_109: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Arc<str> = Arc::<str>::from("");
let mut v_112: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_113: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_114: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_116: Arc<str> = Arc::<str>::from("");
let mut v_117: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_119: Arc<str> = Arc::<str>::from("");
let mut v_120: Arc<str> = Arc::<str>::from("");
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Arc<str> = Arc::<str>::from("");
let mut v_123: Arc<str> = Arc::<str>::from("");
let mut v_124: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_125: Arc<str> = Arc::<str>::from("");
let mut v_126: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_127: Arc<str> = Arc::<str>::from("");
let mut v_128: Arc<str> = Arc::<str>::from("");
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_130: Arc<str> = Arc::<str>::from("");
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_134: Arc<str> = Arc::<str>::from("");
let mut v_135: Arc<str> = Arc::<str>::from("");
let mut v_136: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_137: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_138: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_139: Arc<str> = Arc::<str>::from("");
let mut v_140: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_141: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_143: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
v_103 = __f2.clone();
r_143 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
v_106 = __f2.clone();
v_107 = __f3.clone();
r_143 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_108 = __f0.clone();
v_109 = __f1.clone();
v_110 = __f2.clone();
r_143 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_111 = __f0.clone();
v_112 = __f1.clone();
v_113 = __f2.clone();
v_114 = __f3.clone();
v_115 = __f4.clone();
v_116 = __f5.clone();
v_117 = __f6.clone();
r_143 = __nm_seq(&*(v_111), &*(cp_118));
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
v_121 = __f2.clone();
v_122 = __f3.clone();
r_143 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_123 = __f0.clone();
v_124 = __f1.clone();
v_125 = __f2.clone();
v_126 = __f3.clone();
r_143 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_127 = __f0.clone();
v_128 = __f1.clone();
v_129 = __f2.clone();
v_130 = __f3.clone();
r_143 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_131 = __f0.clone();
v_132 = __f1.clone();
v_133 = __f2.clone();
v_134 = __f3.clone();
r_143 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_135 = __f0.clone();
v_136 = __f1.clone();
v_137 = __f2.clone();
v_138 = __f3.clone();
r_143 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
v_141 = __f2.clone();
v_142 = __f3.clone();
r_143 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_143;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_161(mut cp_187: Arc<str>, mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_162: Arc<str> = Arc::<str>::from("");
let mut v_163: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_164: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_165: Arc<str> = Arc::<str>::from("");
let mut v_166: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_167: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_168: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_169: Arc<str> = Arc::<str>::from("");
let mut v_170: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_171: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_172: Arc<str> = Arc::<str>::from("");
let mut v_173: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_174: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_175: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_176: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_177: Arc<str> = Arc::<str>::from("");
let mut v_178: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_179: Arc<str> = Arc::<str>::from("");
let mut v_180: Arc<str> = Arc::<str>::from("");
let mut v_181: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_182: Arc<str> = Arc::<str>::from("");
let mut v_183: Arc<str> = Arc::<str>::from("");
let mut v_184: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_185: Arc<str> = Arc::<str>::from("");
let mut v_186: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_188: Arc<str> = Arc::<str>::from("");
let mut v_189: Arc<str> = Arc::<str>::from("");
let mut v_190: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_191: Arc<str> = Arc::<str>::from("");
let mut v_192: Arc<str> = Arc::<str>::from("");
let mut v_193: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_194: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_195: Arc<str> = Arc::<str>::from("");
let mut v_196: Arc<str> = Arc::<str>::from("");
let mut v_197: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_198: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_199: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_200: Arc<str> = Arc::<str>::from("");
let mut v_201: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_202: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_203: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_204: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_162 = __f0.clone();
v_163 = __f1.clone();
v_164 = __f2.clone();
r_204 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
v_167 = __f2.clone();
v_168 = __f3.clone();
r_204 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_169 = __f0.clone();
v_170 = __f1.clone();
v_171 = __f2.clone();
r_204 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_172 = __f0.clone();
v_173 = __f1.clone();
v_174 = __f2.clone();
v_175 = __f3.clone();
v_176 = __f4.clone();
v_177 = __f5.clone();
v_178 = __f6.clone();
r_204 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_179 = __f0.clone();
v_180 = __f1.clone();
v_181 = __f2.clone();
v_182 = __f3.clone();
r_204 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_183 = __f0.clone();
v_184 = __f1.clone();
v_185 = __f2.clone();
v_186 = __f3.clone();
r_204 = __nm_seq(&*(v_183), &*(cp_187));
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_188 = __f0.clone();
v_189 = __f1.clone();
v_190 = __f2.clone();
v_191 = __f3.clone();
r_204 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_192 = __f0.clone();
v_193 = __f1.clone();
v_194 = __f2.clone();
v_195 = __f3.clone();
r_204 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_196 = __f0.clone();
v_197 = __f1.clone();
v_198 = __f2.clone();
v_199 = __f3.clone();
r_204 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_200 = __f0.clone();
v_201 = __f1.clone();
v_202 = __f2.clone();
v_203 = __f3.clone();
r_204 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_204;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_28(mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_36: Arc<str> = Arc::<str>::from("");
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_41: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_42: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Arc<str> = Arc::<str>::from("");
let mut v_51: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_52: Arc<str> = Arc::<str>::from("");
let mut v_53: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Arc<str> = Arc::<str>::from("");
let mut v_58: Arc<str> = Arc::<str>::from("");
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Arc<str> = Arc::<str>::from("");
let mut v_62: Arc<str> = Arc::<str>::from("");
let mut v_63: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_64: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_65: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_66: Arc<str> = Arc::<str>::from("");
let mut v_67: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_68: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_70: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
v_42 = __f3.clone();
v_43 = __f4.clone();
v_44 = __f5.clone();
v_45 = __f6.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
v_48 = __f2.clone();
v_49 = __f3.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
v_52 = __f2.clone();
v_53 = __f3.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
v_56 = __f2.clone();
v_57 = __f3.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
v_61 = __f3.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
v_65 = __f3.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_66 = __f0.clone();
v_67 = __f1.clone();
v_68 = __f2.clone();
v_69 = __f3.clone();
r_70 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_70;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_299(mut a0: Tstrata_types_TenantOperationInput) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_317(mut a0: Arc<str>) -> u8 {
return k_strata_kernel_definitions_is_param_name_3394175b(a0);
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_335(mut cp_337: Arc<str>, mut cp_342: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantOperationInput) -> u8 {
let mut t_336: Arc<str> = Arc::<str>::from("");
let mut t_338: u8 = 0u8;
let mut t_339: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_340: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_341: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_343: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_344: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_345: u64 = 0u64;
let mut v_346: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_347: u8 = 0u8;
t_336 = a0.f_0.clone();
t_338 = __nm_seq(&*(t_336), &*(cp_337));
t_339 = a0.f_1.clone();
{ let __nm_s = t_339;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_340 = __f0.clone();
v_341 = __f1.clone();
r_347 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_340, cp_342);
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_343 = __f0.clone();
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_344 = __f0.clone();
v_345 = __f1.clone();
v_346 = __f2.clone();
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_347 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((t_338) & (r_347));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_430(mut a0: Tstrata_types_TenantOperationCondition) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_452(mut a0: Tstrata_types_TenantOperationStep) -> Arc<str> {
return k_strata_kernel_definitions_step_id_65e9c68b(a0);
}

pub fn k_strata_kernel_definitions_reachable_57415fd5(mut a0: Tstrata_types_AutomationDef) -> Tstd_Set_1f9950f9 {
let mut t_0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_2: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_6: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_7: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut x_8: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_15: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_16: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_17: Big = Big::default();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_22: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_23: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_27: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_28: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_29: Tstd_Option_f1785a97 = Tstd_Option_f1785a97::__nm_zero();
let mut v_30: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_32: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_33: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_38: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_39: u8 = 0u8;
let mut t_40: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut r_41: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut r_42: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut x_43: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
t_0 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_1 = a0.f_5.clone();
t_2 = a0.f_4.clone();
t_3 = k_std_map_has_03842140_u(t_0, t_1, t_2);
if (t_3) != 0 {
t_4 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_5 = k_std_set_empty_fc792955();
t_6 = a0.f_4.clone();
r_7 = k_std_set_insert_e9a3b042_u(t_4, t_5, t_6);
} else {
r_7 = k_std_set_empty_fc792955();
}
x_8 = r_7;
t_9 = Big::S(0i64);
t_10 = a0.f_5.clone();
t_11 = k_std_map_size_a1607198(t_10);
t_12 = Big::S(1i64);
t_13 = __nm_badd(t_11, t_12);
t_14 = k_std_array_range_b5e8a0dd_u(t_9, t_13);
t_15 = k_std_set_empty_fc792955();
t_16 = t_15;
t_18 = 0u64;
t_19 = (t_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.definitions.reachable");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_14[__nm_ix(t_18)].clone();
t_21 = k_std_set_elements_5042d8cf(t_16.clone());
t_22 = x_8.clone();
t_24 = 0u64;
t_25 = (t_21.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.definitions.reachable");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_21[__nm_ix(t_24)].clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_28 = a0.f_5.clone();
t_29 = k_std_map_get_23246807_u(t_27, t_28, t_23);
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_f1785a97::C0 => {
r_42 = t_22;
}
__nm_Tstd_Option_f1785a97::C1(__f0) => {
v_30 = __f0.clone();
t_31 = k_strata_kernel_definitions_successors_6c8b892d(v_30);
t_32 = t_22;
t_34 = 0u64;
t_35 = (t_31.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.definitions.reachable");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_31[__nm_ix(t_34)].clone();
t_37 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_38 = a0.f_5.clone();
t_39 = k_std_map_has_03842140_u(t_37, t_38, t_33.clone());
if (t_39) != 0 {
t_40 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
r_41 = k_std_set_insert_e9a3b042_u(t_40, t_32, t_33);
} else {
r_41 = t_32;
}
t_32 = r_41;
t_34 = (t_34).wrapping_add(1u64);
}
r_42 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_22 = r_42;
t_24 = (t_24).wrapping_add(1u64);
}
x_43 = t_22;
t_44 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_16 = k_std_set_union_e15d46f0_u(t_44, t_16, x_43);
t_18 = (t_18).wrapping_add(1u64);
}
return t_16;
}

pub fn k_strata_kernel_definitions_repeated_65409d39(mut a0: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_14: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut r_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.repeated");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_8 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_definitions_repeated_65409d39_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_9 = k_std_array_any_2cbde623_u(t_8, t_1.clone());
t_10 = ((t_9) ^ (1u8));
t_11 = Big::S(1i64);
t_14 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_definitions_repeated_65409d39_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_15 = k_std_array_filter_f106dbf4_u(t_14, a0.clone());
t_16 = __nm_bofu((((t_15.len() as u64)) as u128));
t_17 = __nm_blt(t_11, t_16);
t_18 = ((t_10) & (t_17));
if (t_18) != 0 {
r_19 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.definitions.repeated", &mut __t, __v); __t };
} else {
r_19 = t_1;
}
t_1 = r_19;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_definitions_repeated_65409d39_l_12(mut cp_13: Arc<str>, mut a0: Arc<str>) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0, cp_13);
}

pub fn k_strata_kernel_definitions_repeated_65409d39_l_6(mut cp_7: Arc<str>, mut a0: Arc<str>) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0, cp_7);
}

pub fn k_strata_kernel_definitions_report_85b650e6_u(mut a0: Tstrata_kernel_definitions_ReferenceCheck, mut a1: Arc<str>, mut a2: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut v_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = v_0;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_4 = a2;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_cat(&*(a1), &*(Arc::<str>::from(": ")));
t_3 = __nm_cat(&*(t_2), &*(v_1));
r_4 = { let mut __t = a2; let __v = t_3; __nm_push("strata.kernel.definitions.report", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_5 = r_4;
}
__nm_Tstrata_kernel_definitions_ReferenceCheck::C1 => {
r_5 = a2;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ScheduleId) -> Tstrata_kernel_definitions_ReferenceCheck {
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C1) };
}

pub fn k_strata_kernel_definitions_segment_refere_274e1197_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SegmentId) -> Tstrata_kernel_definitions_ReferenceCheck {
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C1) };
}

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_ac72a09a {
let mut x_0: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_3: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_8: u8 = 0u8;
let mut x_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = k_strata_kernel_settings_definition_4873b07d_u(a0, a1.clone());
x_1 = a1.f_0.clone();
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_2 = __f0.clone();
r_3 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_3) != 0 {
r_8 = 1u8;
} else {
t_6 = { let __c0 = x_1.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_definitions_setting_refere_52ff3485_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_7 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(0u8);
r_8 = k_std_array_any_2cbde623_u(t_6, t_7);
}
x_9 = r_8;
t_10 = ((x_9) ^ (1u8));
if (t_10) != 0 {
t_11 = __nm_cat(&*(Arc::<str>::from("unknown setting ")), &*(x_1));
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
} else {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
return r_12;
}

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u_l_4(mut cp_5: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_5));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_OperationSettingLevel, mut a4: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_6: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_settings_definition_4873b07d_u(a0, a2.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_1 = a2.f_0.clone();
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(", which the tenant does not define")));
t_3 = __nm_cat(&*(Arc::<str>::from(": writes ")), &*(t_2));
t_4 = __nm_cat(&*(a1), &*(t_3));
r_17 = { let mut __t = a4; let __v = t_4; __nm_push("strata.kernel.definitions.setting_write_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_5 = __f0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_6 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_6 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}
_ => {
__nm_trap();
}
}
}
t_7 = k_strata_kernel_settings_is_open_4b796051_u(v_5, r_6);
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = a2.f_0.clone();
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_10 = Arc::<str>::from("person");
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_10 = Arc::<str>::from("tenant");
}
_ => {
__nm_trap();
}
}
}
t_11 = __nm_cat(&*(r_10), &*(Arc::<str>::from(" level, which its definition does not allow")));
t_12 = __nm_cat(&*(Arc::<str>::from(" at the ")), &*(t_11));
t_13 = __nm_cat(&*(t_9), &*(t_12));
t_14 = __nm_cat(&*(Arc::<str>::from(": writes ")), &*(t_13));
t_15 = __nm_cat(&*(a1), &*(t_14));
r_16 = { let mut __t = a4; let __v = t_15; __nm_push("strata.kernel.definitions.setting_write_problems", &mut __t, __v); __t };
} else {
r_16 = a4;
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

pub fn k_strata_kernel_definitions_shape_fits_821e5d4e_u(mut a0: Tstrata_types_Shape, mut a1: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_18: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_23: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_25: u64 = 0u64;
let mut v_26: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_30: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_32: u64 = 0u64;
let mut v_33: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_34: u8 = 0u8;
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_39: u64 = 0u64;
let mut v_40: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 0u8;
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
r_42 = r_6;
}
__nm_Tstrata_types_Shape::C1 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_9 = __f0.clone();
r_13 = 0u8;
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
r_42 = r_13;
}
__nm_Tstrata_types_Shape::C2 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_20 = 1u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_16 = __f0.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_20 = 1u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_20 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_20;
}
__nm_Tstrata_types_Shape::C3 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_27 = 1u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_23 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
v_26 = __f2.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_27 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_27;
}
__nm_Tstrata_types_Shape::C4 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_34 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_30 = __f0.clone();
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
v_33 = __f2.clone();
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_34 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_34;
}
__nm_Tstrata_types_Shape::C5 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_37 = __f0.clone();
r_41 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_41 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
__nm_Tstrata_types_Shape::C6 => {
r_42 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_definitions_step_id_65e9c68b(mut a0: Tstrata_types_TenantOperationStep) -> Arc<str> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_6: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_12: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut v_22: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_36: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_41: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
v_2 = __f2.clone();
r_41 = v_0;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
v_6 = __f3.clone();
r_41 = v_3;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
r_41 = v_7;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
v_16 = __f6.clone();
r_41 = v_10;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
r_41 = v_17;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
v_24 = __f3.clone();
r_41 = v_21;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
v_28 = __f3.clone();
r_41 = v_25;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
v_32 = __f3.clone();
r_41 = v_29;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
v_36 = __f3.clone();
r_41 = v_33;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
r_41 = v_37;
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea(mut a0: Tstrata_types_AutomationStep) -> Arc<Vec<Arc<str>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_6: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_16: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_17: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_18: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_19: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_22: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_24: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_25: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_27: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_28: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_29: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_30: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_31: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_32: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_35: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_36: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_43: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_44: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_45: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_47: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_48: u32 = 0u32;
let mut v_49: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_52: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_53: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_54: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_55: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_58: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_59: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_63: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = { let mut __t = t_2; let __v = Arc::<str>::from("record"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
r_63 = { let mut __t = t_3; let __v = Arc::<str>::from("version"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
t_7 = Arc::new(Vec::<Arc<str>>::new());
r_63 = { let mut __t = t_7; let __v = Arc::<str>::from("version"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_63 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
t_14 = Arc::new(Vec::<Arc<str>>::new());
t_15 = { let mut __t = t_14; let __v = Arc::<str>::from("entry_sequence"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
r_63 = { let mut __t = t_15; let __v = Arc::<str>::from("balance"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
v_19 = __f3.clone();
v_20 = __f4.clone();
t_21 = Arc::new(Vec::<Arc<str>>::new());
r_63 = { let mut __t = t_21; let __v = Arc::<str>::from("message"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
v_25 = __f3.clone();
t_26 = Arc::new(Vec::<Arc<str>>::new());
r_63 = { let mut __t = t_26; let __v = Arc::<str>::from("item"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
v_29 = __f2.clone();
v_30 = __f3.clone();
v_31 = __f4.clone();
v_32 = __f5.clone();
v_33 = __f6.clone();
t_34 = Arc::new(Vec::<Arc<str>>::new());
r_63 = { let mut __t = t_34; let __v = Arc::<str>::from("messages"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
t_37 = Arc::new(Vec::<Arc<str>>::new());
t_38 = { let mut __t = t_37; let __v = Arc::<str>::from("delivery"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
r_63 = { let mut __t = t_38; let __v = Arc::<str>::from("status"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_39 = __f0.clone();
r_63 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_40 = __f0.clone();
r_63 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
v_44 = __f3.clone();
v_45 = __f4.clone();
t_46 = Arc::new(Vec::<Arc<str>>::new());
r_63 = { let mut __t = t_46; let __v = Arc::<str>::from("taken"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
t_50 = Arc::new(Vec::<Arc<str>>::new());
t_51 = { let mut __t = t_50; let __v = Arc::<str>::from("members"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
r_63 = { let mut __t = t_51; let __v = Arc::<str>::from("batches"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
v_54 = __f2.clone();
v_55 = __f3.clone();
t_56 = Arc::new(Vec::<Arc<str>>::new());
t_57 = { let mut __t = t_56; let __v = Arc::<str>::from("approved"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
r_63 = { let mut __t = t_57; let __v = Arc::<str>::from("by"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_63 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = Arc::new(Vec::<Arc<str>>::new());
t_61 = { let mut __t = t_60; let __v = Arc::<str>::from("created"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
t_62 = { let mut __t = t_61; let __v = Arc::<str>::from("changed"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
r_63 = { let mut __t = t_62; let __v = Arc::<str>::from("deleted"); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_63;
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u(mut a0: Tstrata_kernel_definitions_StepCheck, mut a1: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut a2: Tstd_Set_284063f7, mut a3: Tstd_Set_284063f7, mut a4: Arc<Vec<Arc<str>>>) -> Tstd_Tuple3_c152ec2d {
let mut t_0: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut t_1: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut x_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_33: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_34: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_35: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_36: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_37: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_38: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_41: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_42: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_43: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_44: Arc<str> = Arc::<str>::from("");
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut x_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_52: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_53: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_54: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_55: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_56: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_57: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_60: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_61: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_62: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_63: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_64: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_66: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_67: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_68: Arc<str> = Arc::<str>::from("");
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut x_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_75: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_76: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_77: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_78: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_79: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_80: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_81: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_83: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_84: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_85: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_86: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_87: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_88: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_89: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_90: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_91: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_94: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_95: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Arc<str> = Arc::<str>::from("");
let mut v_98: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut x_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_103: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_105: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_107: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_108: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_109: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_110: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_111: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_112: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_113: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_116: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_117: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_118: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_119: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_120: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_121: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_123: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_124: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_125: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_126: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_127: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_128: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_129: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_130: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_132: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_133: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_134: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_135: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_136: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_137: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_138: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_139: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_140: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_141: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_142: Arc<str> = Arc::<str>::from("");
let mut v_143: Arc<str> = Arc::<str>::from("");
let mut v_144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut x_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_150: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_151: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_152: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_153: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_154: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_155: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_156: Big = Big::default();
let mut t_157: Big = Big::default();
let mut t_158: u8 = 0u8;
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Big = Big::default();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut r_164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_165: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_166: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_167: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_168: Arc<str> = Arc::<str>::from("");
let mut v_169: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_170: Arc<str> = Arc::<str>::from("");
let mut v_171: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut x_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Big = Big::default();
let mut t_176: Big = Big::default();
let mut t_177: u8 = 0u8;
let mut t_178: Big = Big::default();
let mut t_179: Big = Big::default();
let mut t_180: u8 = 0u8;
let mut t_181: u8 = 0u8;
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut t_183: Big = Big::default();
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Big = Big::default();
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut r_190: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_191: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_192: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_193: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_194: u64 = 0u64;
let mut t_195: u64 = 0u64;
let mut t_197: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_198: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_199: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_200: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_201: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_202: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_203: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_204: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_205: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_206: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_207: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_208: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_209: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_210: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_211: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_212: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_213: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_214: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_215: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_216: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_217: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_218: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_219: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_220: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_221: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_222: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_223: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_224: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_225: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_226: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_227: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_228: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_229: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_230: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_231: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_232: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_233: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_234: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_235: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_236: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_237: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_238: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_239: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_240: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_241: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut v_243: Arc<str> = Arc::<str>::from("");
let mut v_244: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_245: Arc<str> = Arc::<str>::from("");
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut x_248: Arc<str> = Arc::<str>::from("");
let mut t_249: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_250: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_251: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_252: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_253: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_254: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_255: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_256: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_257: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_258: Arc<str> = Arc::<str>::from("");
let mut v_259: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_260: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut x_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_266: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_267: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_268: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_269: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_270: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_271: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_272: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_273: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_274: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_275: Arc<str> = Arc::<str>::from("");
let mut v_276: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_277: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_278: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Arc<str> = Arc::<str>::from("");
let mut x_281: Arc<str> = Arc::<str>::from("");
let mut v_282: Arc<str> = Arc::<str>::from("");
let mut t_283: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_284: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_285: u8 = 0u8;
let mut t_286: u8 = 0u8;
let mut t_287: Arc<str> = Arc::<str>::from("");
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut r_290: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_291: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_292: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_293: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_294: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_295: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_296: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_297: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_298: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_299: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_300: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_301: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_302: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_303: u64 = 0u64;
let mut t_304: u64 = 0u64;
let mut v_306: Arc<str> = Arc::<str>::from("");
let mut v_307: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_308: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_309: Arc<str> = Arc::<str>::from("");
let mut v_310: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_311: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_312: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_313: Arc<str> = Arc::<str>::from("");
let mut v_314: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_315: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_316: Arc<str> = Arc::<str>::from("");
let mut v_317: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_318: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_319: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_320: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_321: Arc<str> = Arc::<str>::from("");
let mut v_322: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_323: Arc<str> = Arc::<str>::from("");
let mut v_324: Arc<str> = Arc::<str>::from("");
let mut v_325: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_326: Arc<str> = Arc::<str>::from("");
let mut v_327: Arc<str> = Arc::<str>::from("");
let mut v_328: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_329: Arc<str> = Arc::<str>::from("");
let mut v_330: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_331: Arc<str> = Arc::<str>::from("");
let mut v_332: Arc<str> = Arc::<str>::from("");
let mut v_333: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_334: Arc<str> = Arc::<str>::from("");
let mut v_335: Arc<str> = Arc::<str>::from("");
let mut v_336: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_337: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Arc<str> = Arc::<str>::from("");
let mut t_340: Arc<str> = Arc::<str>::from("");
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Arc<str> = Arc::<str>::from("");
let mut v_343: Arc<str> = Arc::<str>::from("");
let mut v_344: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_345: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_346: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_347: Arc<str> = Arc::<str>::from("");
let mut t_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Arc<str> = Arc::<str>::from("");
let mut v_351: Arc<str> = Arc::<str>::from("");
let mut v_352: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_353: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_354: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_355: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_356: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_357: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_358: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_359: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut x_360: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_361: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_362: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_363: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut x_364: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_365: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_366: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_367: Arc<str> = Arc::<str>::from("");
let mut v_368: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_369: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_370: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Arc<str> = Arc::<str>::from("");
let mut x_373: Arc<str> = Arc::<str>::from("");
let mut t_374: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_375: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_376: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_377: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_378: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_379: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_380: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_381: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_382: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_383: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_384: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_385: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
t_0 = Tstd_Tuple3_c152ec2d { f_0: a2, f_1: a3, f_2: a4 };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.steps_problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
x_6 = k_strata_kernel_definitions_step_id_65e9c68b(t_2.clone());
t_7 = k_strata_kernel_definitions_is_param_name_3394175b(x_6.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = t_1.f_2.clone();
t_10 = a0.f_3.clone();
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(": step ")));
t_12 = k_strata_kernel_debug_str_366768f8(x_6.clone());
t_13 = __nm_cat(&*(t_11), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" is not a name")));
r_15 = { let mut __t = t_9; let __v = t_14; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_15 = t_1.f_2.clone();
}
x_16 = r_15;
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_std_set_has_d3ea80de_u(t_17, t_18, x_6.clone());
if (t_19) != 0 {
t_20 = a0.f_3.clone();
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(": step ")));
t_22 = __nm_cat(&*(t_21), &*(x_6.clone()));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" has the name of an input")));
r_24 = { let mut __t = x_16; let __v = t_23; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_24 = x_16;
}
x_25 = r_24;
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
t_29 = a0.f_3.clone();
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(".")));
x_31 = __nm_cat(&*(t_30), &*(x_6.clone()));
t_32 = a0.f_0.clone();
t_33 = a0.f_2.clone();
t_34 = t_1.f_0.clone();
t_35 = a0.f_1.clone();
t_36 = a0.f_0.clone();
t_37 = t_36.f_1.clone();
t_38 = Tstrata_kernel_expr_TypeEnv { f_0: t_33, f_1: t_34, f_2: t_35, f_3: t_37 };
x_39 = k_strata_kernel_definitions_written_proble_038c54d6_u(t_32, x_31, v_27, v_28, t_38, x_25);
t_40 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_41 = t_1.f_0.clone();
t_42 = k_std_set_insert_9d1a40e7_u(t_40, t_41, x_6);
t_43 = t_1.f_1.clone();
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_42, f_1: t_43, f_2: x_39 };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
t_48 = a0.f_3.clone();
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(".")));
x_50 = __nm_cat(&*(t_49), &*(x_6));
t_51 = a0.f_0.clone();
t_52 = a0.f_2.clone();
t_53 = t_1.f_0.clone();
t_54 = a0.f_1.clone();
t_55 = a0.f_0.clone();
t_56 = t_55.f_1.clone();
t_57 = Tstrata_kernel_expr_TypeEnv { f_0: t_52, f_1: t_53, f_2: t_54, f_3: t_56 };
x_58 = k_strata_kernel_definitions_written_proble_038c54d6_u(t_51, x_50.clone(), v_45, v_47, t_57, x_25);
t_59 = a0.f_2.clone();
t_60 = t_1.f_0.clone();
t_61 = a0.f_1.clone();
t_62 = a0.f_0.clone();
t_63 = t_62.f_1.clone();
t_64 = Tstrata_kernel_expr_TypeEnv { f_0: t_59, f_1: t_60, f_2: t_61, f_3: t_63 };
x_65 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_58, x_50, Arc::<str>::from("record"), v_46, t_64, 0u8);
t_66 = t_1.f_0.clone();
t_67 = t_1.f_1.clone();
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_66, f_1: t_67, f_2: x_65 };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_68 = __f0.clone();
v_69 = __f1.clone();
v_70 = __f2.clone();
t_71 = a0.f_3.clone();
t_72 = __nm_cat(&*(t_71), &*(Arc::<str>::from(".")));
x_73 = __nm_cat(&*(t_72), &*(x_6));
t_74 = a0.f_0.clone();
t_75 = k_std_map_empty_d25071cb();
t_76 = a0.f_2.clone();
t_77 = t_1.f_0.clone();
t_78 = a0.f_1.clone();
t_79 = a0.f_0.clone();
t_80 = t_79.f_1.clone();
t_81 = Tstrata_kernel_expr_TypeEnv { f_0: t_76, f_1: t_77, f_2: t_78, f_3: t_80 };
x_82 = k_strata_kernel_definitions_written_proble_038c54d6_u(t_74, x_73.clone(), v_69, t_75, t_81, x_25);
t_83 = a0.f_2.clone();
t_84 = t_1.f_0.clone();
t_85 = a0.f_1.clone();
t_86 = a0.f_0.clone();
t_87 = t_86.f_1.clone();
t_88 = Tstrata_kernel_expr_TypeEnv { f_0: t_83, f_1: t_84, f_2: t_85, f_3: t_87 };
x_89 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_82, x_73, Arc::<str>::from("record"), v_70, t_88, 0u8);
t_90 = t_1.f_0.clone();
t_91 = t_1.f_1.clone();
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_90, f_1: t_91, f_2: x_89 };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
v_94 = __f2.clone();
v_95 = __f3.clone();
v_96 = __f4.clone();
v_97 = __f5.clone();
v_98 = __f6.clone();
t_99 = a0.f_3.clone();
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(".")));
x_101 = __nm_cat(&*(t_100), &*(x_6));
t_102 = a0.f_0.clone();
t_103 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(t_102, v_94);
x_104 = k_strata_kernel_definitions_report_85b650e6_u(t_103, x_101.clone(), x_25);
{ let __nm_s = v_93;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_113 = x_104;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_105 = __f0.clone();
r_113 = x_104;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_106 = __f0.clone();
t_107 = a0.f_2.clone();
t_108 = t_1.f_0.clone();
t_109 = a0.f_1.clone();
t_110 = a0.f_0.clone();
t_111 = t_110.f_1.clone();
t_112 = Tstrata_kernel_expr_TypeEnv { f_0: t_107, f_1: t_108, f_2: t_109, f_3: t_111 };
r_113 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_104, x_101.clone(), Arc::<str>::from("owner"), v_106, t_112, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_114 = r_113;
{ let __nm_s = v_95;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_122 = x_114;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_115 = __f0.clone();
t_116 = a0.f_2.clone();
t_117 = t_1.f_0.clone();
t_118 = a0.f_1.clone();
t_119 = a0.f_0.clone();
t_120 = t_119.f_1.clone();
t_121 = Tstrata_kernel_expr_TypeEnv { f_0: t_116, f_1: t_117, f_2: t_118, f_3: t_120 };
r_122 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_114, x_101.clone(), Arc::<str>::from("scope"), v_115, t_121, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
t_124 = a0.f_2.clone();
t_125 = t_1.f_0.clone();
t_126 = a0.f_1.clone();
t_127 = a0.f_0.clone();
t_128 = t_127.f_1.clone();
t_129 = Tstrata_kernel_expr_TypeEnv { f_0: t_124, f_1: t_125, f_2: t_126, f_3: t_128 };
x_130 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_123, x_101.clone(), Arc::<str>::from("amount"), v_96, t_129, 0u8);
{ let __nm_s = v_98;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_138 = x_130;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_131 = __f0.clone();
t_132 = a0.f_2.clone();
t_133 = t_1.f_0.clone();
t_134 = a0.f_1.clone();
t_135 = a0.f_0.clone();
t_136 = t_135.f_1.clone();
t_137 = Tstrata_kernel_expr_TypeEnv { f_0: t_132, f_1: t_133, f_2: t_134, f_3: t_136 };
r_138 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_130, x_101, Arc::<str>::from("reference"), v_131, t_137, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
t_140 = t_1.f_0.clone();
t_141 = t_1.f_1.clone();
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_140, f_1: t_141, f_2: x_139 };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_142 = __f0.clone();
v_143 = __f1.clone();
v_144 = __f2.clone();
v_145 = __f3.clone();
t_146 = a0.f_3.clone();
t_147 = __nm_cat(&*(t_146), &*(Arc::<str>::from(".")));
x_148 = __nm_cat(&*(t_147), &*(x_6));
t_149 = a0.f_2.clone();
t_150 = t_1.f_0.clone();
t_151 = a0.f_1.clone();
t_152 = a0.f_0.clone();
t_153 = t_152.f_1.clone();
t_154 = Tstrata_kernel_expr_TypeEnv { f_0: t_149, f_1: t_150, f_2: t_151, f_3: t_153 };
x_155 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_148.clone(), Arc::<str>::from("reference"), v_144, t_154, 0u8);
t_156 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_157 = __nm_bofu(((__nm_sblen(&*(v_145))) as u128));
t_158 = __nm_blt(t_156, t_157);
if (t_158) != 0 {
t_159 = __nm_cat(&*(x_148), &*(Arc::<str>::from(": a reason is at most ")));
t_160 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_161 = __nm_bdec(t_160);
t_162 = __nm_cat(&*(t_159), &*(t_161));
t_163 = __nm_cat(&*(t_162), &*(Arc::<str>::from(" bytes")));
r_164 = { let mut __t = x_155; let __v = t_163; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_164 = x_155;
}
x_165 = r_164;
t_166 = t_1.f_0.clone();
t_167 = t_1.f_1.clone();
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_166, f_1: t_167, f_2: x_165 };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
v_170 = __f2.clone();
v_171 = __f3.clone();
t_172 = a0.f_3.clone();
t_173 = __nm_cat(&*(t_172), &*(Arc::<str>::from(".")));
x_174 = __nm_cat(&*(t_173), &*(x_6));
t_175 = __nm_bofu((((v_169.len() as u64)) as u128));
t_176 = Big::S(2i64);
t_177 = __nm_blt(t_175, t_176);
t_178 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_179 = __nm_bofu((((v_169.len() as u64)) as u128));
t_180 = __nm_blt(t_178, t_179);
t_181 = ((t_177) | (t_180));
if (t_181) != 0 {
t_182 = __nm_cat(&*(x_174.clone()), &*(Arc::<str>::from(": a transaction has 2 to ")));
t_183 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_184 = __nm_bdec(t_183);
t_185 = __nm_cat(&*(t_182), &*(t_184));
t_186 = __nm_cat(&*(t_185), &*(Arc::<str>::from(" legs, not ")));
t_187 = __nm_bofu((((v_169.len() as u64)) as u128));
t_188 = __nm_bdec(t_187);
t_189 = __nm_cat(&*(t_186), &*(t_188));
r_190 = { let mut __t = x_25; let __v = t_189; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_190 = x_25;
}
x_191 = r_190;
t_192 = x_191;
t_194 = 0u64;
t_195 = (v_169.len() as u64);
'l_L_196: loop {
__nm_tick("strata.kernel.definitions.steps_problems");
if ((((t_194) >= (t_195)) as u8)) != 0 {
break 'l_L_196;
} else {
}
t_193 = v_169[__nm_ix(t_194)].clone();
t_197 = a0.f_0.clone();
t_198 = t_193.f_1.clone();
t_199 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(t_197, t_198);
x_200 = k_strata_kernel_definitions_report_85b650e6_u(t_199, x_174.clone(), t_192);
t_201 = t_193.f_0.clone();
{ let __nm_s = t_201;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_210 = x_200;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_202 = __f0.clone();
r_210 = x_200;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_203 = __f0.clone();
t_204 = a0.f_2.clone();
t_205 = t_1.f_0.clone();
t_206 = a0.f_1.clone();
t_207 = a0.f_0.clone();
t_208 = t_207.f_1.clone();
t_209 = Tstrata_kernel_expr_TypeEnv { f_0: t_204, f_1: t_205, f_2: t_206, f_3: t_208 };
r_210 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_200, x_174.clone(), Arc::<str>::from("owner"), v_203, t_209, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_211 = r_210;
t_212 = t_193.f_2.clone();
{ let __nm_s = t_212;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_220 = x_211;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_213 = __f0.clone();
t_214 = a0.f_2.clone();
t_215 = t_1.f_0.clone();
t_216 = a0.f_1.clone();
t_217 = a0.f_0.clone();
t_218 = t_217.f_1.clone();
t_219 = Tstrata_kernel_expr_TypeEnv { f_0: t_214, f_1: t_215, f_2: t_216, f_3: t_218 };
r_220 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_211, x_174.clone(), Arc::<str>::from("scope"), v_213, t_219, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_221 = r_220;
t_222 = t_193.f_3.clone();
t_223 = a0.f_2.clone();
t_224 = t_1.f_0.clone();
t_225 = a0.f_1.clone();
t_226 = a0.f_0.clone();
t_227 = t_226.f_1.clone();
t_228 = Tstrata_kernel_expr_TypeEnv { f_0: t_223, f_1: t_224, f_2: t_225, f_3: t_227 };
x_229 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_221, x_174.clone(), Arc::<str>::from("amount"), t_222, t_228, 0u8);
t_192 = x_229;
t_194 = (t_194).wrapping_add(1u64);
}
x_230 = t_192;
{ let __nm_s = v_171;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_238 = x_230;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_231 = __f0.clone();
t_232 = a0.f_2.clone();
t_233 = t_1.f_0.clone();
t_234 = a0.f_1.clone();
t_235 = a0.f_0.clone();
t_236 = t_235.f_1.clone();
t_237 = Tstrata_kernel_expr_TypeEnv { f_0: t_232, f_1: t_233, f_2: t_234, f_3: t_236 };
r_238 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_230, x_174, Arc::<str>::from("reference"), v_231, t_237, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_239 = r_238;
t_240 = t_1.f_0.clone();
t_241 = t_1.f_1.clone();
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_240, f_1: t_241, f_2: x_239 };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_242 = __f0.clone();
v_243 = __f1.clone();
v_244 = __f2.clone();
v_245 = __f3.clone();
t_246 = a0.f_3.clone();
t_247 = __nm_cat(&*(t_246), &*(Arc::<str>::from(".")));
x_248 = __nm_cat(&*(t_247), &*(x_6));
t_249 = a0.f_2.clone();
t_250 = t_1.f_0.clone();
t_251 = a0.f_1.clone();
t_252 = a0.f_0.clone();
t_253 = t_252.f_1.clone();
t_254 = Tstrata_kernel_expr_TypeEnv { f_0: t_249, f_1: t_250, f_2: t_251, f_3: t_253 };
x_255 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_248, Arc::<str>::from("reference"), v_244, t_254, 0u8);
t_256 = t_1.f_0.clone();
t_257 = t_1.f_1.clone();
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_256, f_1: t_257, f_2: x_255 };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_258 = __f0.clone();
v_259 = __f1.clone();
v_260 = __f2.clone();
v_261 = __f3.clone();
t_262 = a0.f_3.clone();
t_263 = __nm_cat(&*(t_262), &*(Arc::<str>::from(".")));
x_264 = __nm_cat(&*(t_263), &*(x_6.clone()));
t_265 = a0.f_0.clone();
t_266 = t_1.f_0.clone();
t_267 = a0.f_1.clone();
x_268 = k_strata_kernel_definitions_find_problems_47705862_u(t_265, x_264, v_259, v_260, v_261, t_266, t_267, x_25);
t_269 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_270 = t_1.f_0.clone();
t_271 = k_std_set_insert_9d1a40e7_u(t_269, t_270, x_6.clone());
t_272 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_273 = t_1.f_1.clone();
t_274 = k_std_set_insert_9d1a40e7_u(t_272, t_273, x_6);
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_271, f_1: t_274, f_2: x_268 };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_275 = __f0.clone();
v_276 = __f1.clone();
v_277 = __f2.clone();
v_278 = __f3.clone();
t_279 = a0.f_3.clone();
t_280 = __nm_cat(&*(t_279), &*(Arc::<str>::from(".")));
x_281 = __nm_cat(&*(t_280), &*(x_6));
{ let __nm_s = v_276;
match &*__nm_s.v {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_282 = __f0.clone();
t_283 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_284 = t_1.f_1.clone();
t_285 = k_std_set_has_d3ea80de_u(t_283, t_284, v_282.clone());
t_286 = ((t_285) ^ (1u8));
if (t_286) != 0 {
t_287 = __nm_cat(&*(x_281.clone()), &*(Arc::<str>::from(": tests ")));
t_288 = __nm_cat(&*(t_287), &*(v_282));
t_289 = __nm_cat(&*(t_288), &*(Arc::<str>::from(", which is not a find-record step before it")));
r_290 = { let mut __t = x_25; let __v = t_289; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_290 = x_25;
}
r_298 = r_290;
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
v_291 = __f0.clone();
t_292 = a0.f_2.clone();
t_293 = t_1.f_0.clone();
t_294 = a0.f_1.clone();
t_295 = a0.f_0.clone();
t_296 = t_295.f_1.clone();
t_297 = Tstrata_kernel_expr_TypeEnv { f_0: t_292, f_1: t_293, f_2: t_294, f_3: t_296 };
r_298 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_281.clone(), Arc::<str>::from("condition"), v_291, t_297, 1u8);
}
_ => {
__nm_trap();
}
}
}
x_299 = r_298;
t_300 = k_std_array_concat_3be11c0c_u(v_277.clone(), v_278.clone());
t_301 = x_299;
t_303 = 0u64;
t_304 = (t_300.len() as u64);
'l_L_305: loop {
__nm_tick("strata.kernel.definitions.steps_problems");
if ((((t_303) >= (t_304)) as u8)) != 0 {
break 'l_L_305;
} else {
}
t_302 = t_300[__nm_ix(t_303)].clone();
{ let __nm_s = t_302.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_306 = __f0.clone();
v_307 = __f1.clone();
v_308 = __f2.clone();
r_355 = t_301;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_309 = __f0.clone();
v_310 = __f1.clone();
v_311 = __f2.clone();
v_312 = __f3.clone();
r_355 = t_301;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_313 = __f0.clone();
v_314 = __f1.clone();
v_315 = __f2.clone();
r_355 = t_301;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_316 = __f0.clone();
v_317 = __f1.clone();
v_318 = __f2.clone();
v_319 = __f3.clone();
v_320 = __f4.clone();
v_321 = __f5.clone();
v_322 = __f6.clone();
r_355 = t_301;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_323 = __f0.clone();
v_324 = __f1.clone();
v_325 = __f2.clone();
v_326 = __f3.clone();
r_355 = t_301;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_327 = __f0.clone();
v_328 = __f1.clone();
v_329 = __f2.clone();
v_330 = __f3.clone();
r_355 = t_301;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_331 = __f0.clone();
v_332 = __f1.clone();
v_333 = __f2.clone();
v_334 = __f3.clone();
r_355 = t_301;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_335 = __f0.clone();
v_336 = __f1.clone();
v_337 = __f2.clone();
v_338 = __f3.clone();
t_339 = __nm_cat(&*(x_281.clone()), &*(Arc::<str>::from(": step ")));
t_340 = k_strata_kernel_definitions_step_id_65e9c68b(t_302);
t_341 = __nm_cat(&*(t_339), &*(t_340));
t_342 = __nm_cat(&*(t_341), &*(Arc::<str>::from(" is a find or a branch, which a branch does not hold")));
r_355 = { let mut __t = t_301; let __v = t_342; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_343 = __f0.clone();
v_344 = __f1.clone();
v_345 = __f2.clone();
v_346 = __f3.clone();
t_347 = __nm_cat(&*(x_281.clone()), &*(Arc::<str>::from(": step ")));
t_348 = k_strata_kernel_definitions_step_id_65e9c68b(t_302);
t_349 = __nm_cat(&*(t_347), &*(t_348));
t_350 = __nm_cat(&*(t_349), &*(Arc::<str>::from(" is a find or a branch, which a branch does not hold")));
r_355 = { let mut __t = t_301; let __v = t_350; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_351 = __f0.clone();
v_352 = __f1.clone();
v_353 = __f2.clone();
v_354 = __f3.clone();
r_355 = t_301;
}
_ => {
__nm_trap();
}
}
}
t_301 = r_355;
t_303 = (t_303).wrapping_add(1u64);
}
x_356 = t_301;
t_357 = t_1.f_0.clone();
t_358 = t_1.f_1.clone();
t_359 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(a0.clone(), v_277, t_357, t_358, x_356);
x_360 = t_359.f_2.clone();
t_361 = t_1.f_0.clone();
t_362 = t_1.f_1.clone();
t_363 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(a0.clone(), v_278, t_361, t_362, x_360);
x_364 = t_363.f_2.clone();
t_365 = t_1.f_0.clone();
t_366 = t_1.f_1.clone();
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_365, f_1: t_366, f_2: x_364 };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_367 = __f0.clone();
v_368 = __f1.clone();
v_369 = __f2.clone();
v_370 = __f3.clone();
t_371 = a0.f_3.clone();
t_372 = __nm_cat(&*(t_371), &*(Arc::<str>::from(".")));
x_373 = __nm_cat(&*(t_372), &*(x_6));
t_374 = a0.f_2.clone();
t_375 = t_1.f_0.clone();
t_376 = a0.f_1.clone();
t_377 = a0.f_0.clone();
t_378 = t_377.f_1.clone();
t_379 = Tstrata_kernel_expr_TypeEnv { f_0: t_374, f_1: t_375, f_2: t_376, f_3: t_378 };
x_380 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_373.clone(), Arc::<str>::from("value"), v_370, t_379, 0u8);
t_381 = a0.f_0.clone();
x_382 = k_strata_kernel_definitions_setting_write__5434f66c_u(t_381, x_373, v_368, v_369, x_380);
t_383 = t_1.f_0.clone();
t_384 = t_1.f_1.clone();
r_385 = Tstd_Tuple3_c152ec2d { f_0: t_383, f_1: t_384, f_2: x_382 };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_385;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_definitions_successors_6c8b892d(mut a0: Tstrata_types_AutomationStepDef) -> Arc<Vec<Tstrata_types_StepName>> {
let mut t_0: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_5: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_9: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_15: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_17: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_18: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_19: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_21: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_22: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_24: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_25: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_26: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_28: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_29: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_30: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_33: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_34: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_35: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_36: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_40: u32 = 0u32;
let mut v_41: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_43: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_44: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_45: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_46: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_49: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_50: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_51: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut x_52: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_53: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut v_54: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_55: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut x_56: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_57: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut v_58: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_59: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
v_10 = __f2.clone();
v_11 = __f3.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
v_15 = __f3.clone();
v_16 = __f4.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
v_20 = __f3.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
v_23 = __f2.clone();
v_24 = __f3.clone();
v_25 = __f4.clone();
v_26 = __f5.clone();
v_27 = __f6.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_30 = __f0.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_31 = __f0.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
v_36 = __f4.clone();
t_37 = Arc::new(Vec::<Tstrata_types_StepName>::new());
t_38 = { let mut __t = t_37; let __v = v_35; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
r_51 = { let mut __t = t_38; let __v = v_36; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
t_42 = Arc::new(Vec::<Tstrata_types_StepName>::new());
r_51 = { let mut __t = t_42; let __v = v_41; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
v_45 = __f2.clone();
v_46 = __f3.clone();
t_47 = Arc::new(Vec::<Tstrata_types_StepName>::new());
t_48 = { let mut __t = t_47; let __v = v_45; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
r_51 = { let mut __t = t_48; let __v = v_46; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
r_51 = Arc::new(Vec::<Tstrata_types_StepName>::new());
}
_ => {
__nm_trap();
}
}
}
x_52 = r_51;
t_53 = a0.f_1.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_55 = x_52;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_54 = __f0.clone();
r_55 = { let mut __t = x_52; let __v = v_54; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_56 = r_55;
t_57 = a0.f_4.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_aee9d329::C0 => {
r_59 = x_56;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_58 = __f0.clone();
r_59 = { let mut __t = x_56; let __v = v_58; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_59;
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TemplateId) -> Tstrata_kernel_definitions_ReferenceCheck {
let mut t_0: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut v_1: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_3: u8 = 0u8;
let mut t_4: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut v_5: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut x_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_16.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_4aadd276::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_3 = k_std_map_has_5bd37e71_u(t_2, v_1, a1.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_3) != 0 {
r_8 = 1u8;
} else {
t_4 = a0.f_17.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_08182db2::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_7 = k_std_map_has_ed48918e_u(t_6, v_5, a1.clone());
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
x_9 = r_8;
t_10 = ((x_9) ^ (1u8));
if (t_10) != 0 {
t_11 = a1.f_0.clone();
t_12 = __nm_cat(&*(Arc::<str>::from("names template ")), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(", which the tenant does not define")));
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_13)) };
} else {
r_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(r_14)) };
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_1: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut x_3: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Big = Big::default();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut x_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_25: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_27: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_28: u8 = 0u8;
let mut x_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut r_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut x_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_42: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_43: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut r_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_52: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_53: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut r_59: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_62: u8 = 0u8;
let mut v_63: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>);
let mut t_76: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_77: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut x_78: u8 = 0u8;
let mut t_79: u8 = 0u8;
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut r_85: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_89: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_90: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_91: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_92: u8 = 0u8;
let mut t_93: u8 = 0u8;
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut r_97: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_98: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_99: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_100: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_101: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_102: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_103: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_104: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_105: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_106: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_107: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_110: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_111: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_112: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut x_113: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut t_114: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_115: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_117: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_118: Tstrata_types_TriggerEvent = Tstrata_types_TriggerEvent::__nm_zero();
let mut t_119: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_120: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_121: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_10.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_bef05adb(v_1);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = k_strata_kernel_limits_MAX_TRIGGERS_2a438558(0u8);
t_5 = __nm_bofu((((x_3.len() as u64)) as u128));
t_6 = __nm_blt(t_4, t_5);
if (t_6) != 0 {
t_7 = __nm_bofu((((x_3.len() as u64)) as u128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" triggers is more than the maximum of ")));
t_11 = k_strata_kernel_limits_MAX_TRIGGERS_2a438558(0u8);
t_12 = __nm_bdec(t_11);
t_13 = __nm_cat(&*(t_10), &*(t_12));
r_14 = { let mut __t = a2; let __v = t_13; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_14 = a2;
}
x_15 = r_14;
t_16 = x_15;
t_18 = 0u64;
t_19 = (x_3.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.definitions.trigger_problems");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = x_3[__nm_ix(t_18)].clone();
t_21 = t_17.f_0.clone();
t_22 = t_21.f_0.clone();
x_23 = __nm_cat(&*(Arc::<str>::from("trigger ")), &*(t_22));
t_24 = a0.f_11.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_27 = t_17.f_3.clone();
r_28 = k_std_map_has_c4ce051a_u(t_26, v_25, t_27);
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
t_30 = ((x_29) ^ (1u8));
if (t_30) != 0 {
t_31 = __nm_cat(&*(x_23.clone()), &*(Arc::<str>::from(": unknown automation ")));
t_32 = t_17.f_3.clone();
t_33 = t_32.f_0.clone();
t_34 = __nm_cat(&*(t_31), &*(t_33));
r_35 = { let mut __t = t_16; let __v = t_34; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_35 = t_16;
}
x_36 = r_35;
t_37 = t_17.f_1.clone();
x_38 = k_strata_kernel_definitions_event_referenc_a2a1bcfd_u(a0.clone(), t_37, x_23.clone(), x_36);
t_39 = t_17.f_1.clone();
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_40 = __f0.clone();
t_41 = k_std_map_empty_709d5aea();
x_42 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_40.clone(), t_41);
t_43 = x_42.f_0.clone();
t_44 = x_42.f_1.clone();
t_45 = ((t_44) ^ (1u8));
if (t_45) != 0 {
t_46 = __nm_cat(&*(x_23.clone()), &*(Arc::<str>::from(": unknown object type ")));
t_47 = v_40.f_0.clone();
t_48 = __nm_cat(&*(t_46), &*(t_47));
r_49 = { let mut __t = x_38; let __v = t_48; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_49 = x_38;
}
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_43, f_1: r_49 };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
t_52 = k_std_map_empty_709d5aea();
x_53 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_50.clone(), t_52);
t_54 = x_53.f_1.clone();
t_55 = ((t_54) ^ (1u8));
if (t_55) != 0 {
t_56 = __nm_cat(&*(x_23.clone()), &*(Arc::<str>::from(": unknown object type ")));
t_57 = v_50.f_0.clone();
t_58 = __nm_cat(&*(t_56), &*(t_57));
r_59 = { let mut __t = x_38; let __v = t_58; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_59 = x_38;
}
x_60 = r_59;
t_61 = x_53.f_0.clone();
t_62 = x_53.f_1.clone();
if (t_62) != 0 {
{ let __nm_s = v_51;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_86 = x_60;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_63 = __f0.clone();
t_75 = { let __c0 = v_50.clone(); let __c1 = v_63.clone(); (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_64(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_76 = a0.f_7.clone();
t_77 = k_std_map_values_c92b1204(t_76);
x_78 = k_std_array_any_9f370724_u(t_75, t_77);
t_79 = ((x_78) ^ (1u8));
if (t_79) != 0 {
t_80 = __nm_cat(&*(x_23.clone()), &*(Arc::<str>::from(": no workflow of ")));
t_81 = v_50.f_0.clone();
t_82 = __nm_cat(&*(t_80), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(" has a transition ")));
t_84 = __nm_cat(&*(t_83), &*(v_63));
r_85 = { let mut __t = x_60; let __v = t_84; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_85 = x_60;
}
r_86 = r_85;
}
_ => {
__nm_trap();
}
}
}
r_87 = r_86;
} else {
r_87 = x_60;
}
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_61, f_1: r_87 };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_88 = __f0.clone();
t_89 = k_std_map_empty_709d5aea();
x_90 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_88.clone(), t_89);
t_91 = x_90.f_0.clone();
t_92 = x_90.f_1.clone();
t_93 = ((t_92) ^ (1u8));
if (t_93) != 0 {
t_94 = __nm_cat(&*(x_23.clone()), &*(Arc::<str>::from(": unknown object type ")));
t_95 = v_88.f_0.clone();
t_96 = __nm_cat(&*(t_94), &*(t_95));
r_97 = { let mut __t = x_38; let __v = t_96; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_97 = x_38;
}
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_91, f_1: r_97 };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_98 = __f0.clone();
t_99 = k_std_map_empty_709d5aea();
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_99, f_1: x_38 };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_100 = __f0.clone();
t_101 = k_std_map_empty_709d5aea();
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_101, f_1: x_38 };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_102 = __f0.clone();
t_103 = k_std_map_empty_709d5aea();
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_103, f_1: x_38 };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_104 = __f0.clone();
t_105 = k_std_map_empty_709d5aea();
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_105, f_1: x_38 };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_106 = __f0.clone();
t_107 = k_std_map_empty_709d5aea();
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_107, f_1: x_38 };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_108 = __f0.clone();
t_109 = k_std_map_empty_709d5aea();
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_109, f_1: x_38 };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_110 = __f0.clone();
t_111 = k_std_map_empty_709d5aea();
r_112 = Tstd_Tuple2_4f77ba47 { f_0: t_111, f_1: x_38 };
}
_ => {
__nm_trap();
}
}
}
x_113 = r_112;
t_114 = t_17.f_2.clone();
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_122 = x_113.f_1.clone();
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_115 = __f0.clone();
t_116 = x_113.f_1.clone();
t_117 = x_113.f_0.clone();
t_118 = t_17.f_1.clone();
t_119 = k_strata_kernel_definitions_event_params_5bae2f93(t_118);
t_120 = a0.f_1.clone();
t_121 = Tstrata_kernel_expr_TypeEnv { f_0: t_117, f_1: t_119, f_2: a1.clone(), f_3: t_120 };
r_122 = k_strata_kernel_definitions_check_expr_f11bd369_u(t_116, x_23, Arc::<str>::from("condition"), v_115, t_121, 1u8);
}
_ => {
__nm_trap();
}
}
}
t_16 = r_122;
t_18 = (t_18).wrapping_add(1u64);
}
return t_16;
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_64(mut cp_66: Tstrata_types_ObjectTypeId, mut cp_71: Arc<str>, mut a0: Tstrata_types_WorkflowDef) -> u8 {
let mut t_65: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_67: u8 = 0u8;
let mut t_72: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>);
let mut t_73: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_74: u8 = 0u8;
t_65 = a0.f_1.clone();
t_67 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_65, cp_66);
t_72 = { let __c0 = cp_71; (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> u8 { k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_68(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>) };
t_73 = a0.f_4.clone();
t_74 = k_std_array_any_72c0b847_u(t_72, t_73);
return ((t_67) & (t_74));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_68(mut cp_70: Arc<str>, mut a0: Tstrata_types_WorkflowTransition) -> u8 {
let mut t_69: Arc<str> = Arc::<str>::from("");
t_69 = a0.f_0.clone();
return __nm_seq(&*(t_69), &*(cp_70));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut x_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_34: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_41: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_42: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_44: u64 = 0u64;
let mut v_45: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_46: u8 = 0u8;
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut r_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_55: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_56: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_57: Big = Big::default();
let mut t_58: u8 = 0u8;
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut r_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_61: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: u8 = 0u8;
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut r_66: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_definitions_uniques_78652d1e(a0.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.definitions.unique_problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = a0.f_0.clone();
t_7 = t_6.f_0.clone();
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(".")));
t_9 = t_2.f_0.clone();
t_10 = t_9.f_0.clone();
x_11 = __nm_cat(&*(t_8), &*(t_10));
t_12 = t_2.f_1.clone();
x_13 = __nm_bofu((((t_12.len() as u64)) as u128));
t_14 = k_strata_kernel_limits_MIN_UNIQUE_FIELDS_6545d3e7(0u8);
t_15 = __nm_ble(t_14, x_13.clone());
t_16 = k_strata_kernel_limits_MAX_UNIQUE_FIELDS_52abc6d1(0u8);
t_17 = __nm_ble(x_13.clone(), t_16);
t_18 = ((t_15) & (t_17));
t_19 = ((t_18) ^ (1u8));
if (t_19) != 0 {
t_20 = __nm_cat(&*(x_11.clone()), &*(Arc::<str>::from(": a unique constraint names ")));
t_21 = __nm_bdec(x_13.clone());
t_22 = __nm_cat(&*(t_20), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" fields, not two to four")));
r_24 = { let mut __t = t_1; let __v = t_23; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_24 = t_1;
}
x_25 = r_24;
t_26 = t_2.f_1.clone();
t_27 = x_25;
t_29 = 0u64;
t_30 = (t_26.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.definitions.unique_problems");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_26[__nm_ix(t_29)].clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_33 = a0.f_2.clone();
t_34 = k_std_map_get_57f6cd71_u(t_32, t_33, t_28.clone());
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_35 = __nm_cat(&*(x_11.clone()), &*(Arc::<str>::from(": unknown field ")));
t_36 = t_28.f_0.clone();
t_37 = __nm_cat(&*(t_35), &*(t_36));
r_52 = { let mut __t = t_27; let __v = t_37; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_38 = __f0.clone();
t_39 = v_38.f_2.clone();
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_46 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_46 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_46 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_46 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
r_46 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_42 = __f0.clone();
r_46 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
v_45 = __f2.clone();
r_46 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_46 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_46) != 0 {
t_47 = __nm_cat(&*(x_11.clone()), &*(Arc::<str>::from(": ")));
t_48 = t_28.f_0.clone();
t_49 = __nm_cat(&*(t_47), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" is a list field")));
r_51 = { let mut __t = t_27; let __v = t_50; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_51 = t_27;
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_52;
t_29 = (t_29).wrapping_add(1u64);
}
x_53 = t_27;
t_54 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_55 = t_2.f_1.clone();
t_56 = k_std_set_of_array_9490bc44_u(t_54, t_55);
t_57 = k_std_set_size_ba4be943(t_56);
t_58 = __nm_blt(t_57, x_13);
if (t_58) != 0 {
t_59 = __nm_cat(&*(x_11.clone()), &*(Arc::<str>::from(": names a field twice")));
r_60 = { let mut __t = x_53; let __v = t_59; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_60 = x_53;
}
x_61 = r_60;
t_62 = t_2.f_2.clone();
t_63 = k_std_str_trim_f3b21b62(t_62);
t_64 = __nm_seq(&*(t_63), &*(Arc::<str>::from("")));
if (t_64) != 0 {
t_65 = __nm_cat(&*(x_11), &*(Arc::<str>::from(": a unique constraint needs a message")));
r_66 = { let mut __t = x_61; let __v = t_65; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_66 = x_61;
}
t_1 = r_66;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_definitions_uniques_78652d1e(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Tstrata_types_UniqueDef>> {
let mut t_0: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_1: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_UniqueDef>::new());
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_1c697a39(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_43abfc77, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_7: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut r_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a2.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = a2.f_0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from(": unknown object type ")), &*(t_3));
t_5 = __nm_cat(&*(a1), &*(t_4));
r_25 = { let mut __t = a5; let __v = t_5; __nm_push("strata.kernel.definitions.written_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0.clone();
t_7 = k_std_map_entries_72a575c4(a3);
t_8 = a5;
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.definitions.written_problems");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = v_6.f_2.clone();
t_15 = t_9.f_0.clone();
t_16 = k_std_map_has_e02d1ba1_u(t_13, t_14, t_15);
if (t_16) != 0 {
r_21 = t_8;
} else {
t_17 = t_9.f_0.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from(": unknown field ")), &*(t_18));
t_20 = __nm_cat(&*(a1.clone()), &*(t_19));
r_21 = { let mut __t = t_8; let __v = t_20; __nm_push("strata.kernel.definitions.written_problems", &mut __t, __v); __t };
}
t_22 = t_9.f_0.clone();
t_23 = t_22.f_0.clone();
t_24 = t_9.f_1.clone();
t_8 = k_strata_kernel_definitions_check_expr_f11bd369_u(r_21, a1.clone(), t_23, t_24, a4.clone(), 0u8);
t_10 = (t_10).wrapping_add(1u64);
}
r_25 = t_8;
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_duties_SEPARATIONS_54ab75b5(mut a0: u8) -> Arc<Vec<Tstrata_kernel_duties_Separation>> {
let mut t_0: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_kernel_duties_Separation = Tstrata_kernel_duties_Separation::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_kernel_duties_Separation>::new());
t_1 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_2 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_3 = Tstrata_kernel_duties_Separation { f_0: Arc::<str>::from("ledger-adjust-and-review"), f_1: Arc::<str>::from("posts ledger adjustments"), f_2: t_1, f_3: Arc::<str>::from("reviews the ledger"), f_4: t_2 };
return { let mut __t = t_0; let __v = t_3; __nm_push("strata.kernel.duties.SEPARATIONS", &mut __t, __v); __t };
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

pub fn k_strata_kernel_expr_Row_as_record_9b9f3838(mut a0: Tstrata_kernel_expr_Row) -> Tstrata_kernel_model_core_tenant_rule_language_Record {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>);
let mut t_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_fb6d630f { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>);
t_0 = k_strata_kernel_expr_Row_system_attribute_fa5c2375(a0.clone());
t_1 = k_strata_kernel_expr_Row_field_0a6d7961(a0);
return Tstrata_kernel_model_core_tenant_rule_language_Record { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_fb6d630f { k_strata_kernel_expr_Row_field_0a6d7961_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_fb6d630f>) };
}

pub fn k_strata_kernel_expr_Row_field_0a6d7961_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<str>) -> Tstrata_types_Result_fb6d630f {
let mut t_2: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Tstrata_types_Result_fb6d630f = Tstrata_types_Result_fb6d630f::__nm_zero();
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_3 = __f0.clone();
t_4 = cp_1.f_0.clone();
t_5 = k_strata_kernel_state_Record_get_4ef205d7_u(t_4, v_3);
r_8 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C0(t_5)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_6);
r_8 = Tstrata_types_Result_fb6d630f { v: Arc::new(__nm_Tstrata_types_Result_fb6d630f::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375(mut a0: Tstrata_kernel_expr_Row) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Value { k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>) };
}

pub fn k_strata_kernel_expr_Row_system_attribute_fa5c2375_l_0(mut cp_1: Tstrata_kernel_expr_Row, mut a0: Arc<str>) -> Tstrata_types_Value {
let mut t_2: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_3: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = k_strata_kernel_expr_system_attribute_0b598687_u(t_2, a0);
{ let __nm_s = t_3;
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
return r_5;
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_0(mut cp_25: Tstrata_kernel_expr_Scopes, mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> {
return { let __c0 = cp_25; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_1(mut cp_23: Tstrata_kernel_expr_Scopes, mut cp_24: Arc<str>, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>> {
return { let __c0 = cp_23; let __c1 = a0; let __c2 = cp_24; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_2(mut cp_20: Tstrata_kernel_expr_Scopes, mut cp_21: Arc<str>, mut cp_22: Arc<str>, mut a0: Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d> {
return { let __c0 = cp_20; let __c1 = cp_21; let __c2 = cp_22; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_f9bc265d { k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>) };
}

pub fn k_strata_kernel_expr_Scopes_ancestor_of_72f7317d_l_3(mut cp_4: Tstrata_kernel_expr_Scopes, mut cp_7: Arc<str>, mut cp_11: Arc<str>, mut cp_12: Tstrata_types_RecordId, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d {
let mut t_5: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_6: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_10: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_18: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut r_19: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
t_5 = cp_4.f_0.clone();
t_6 = t_5.f_7.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
t_8 = __nm_cat(&*(cp_7), &*(Arc::<str>::from(" cannot be walked here")));
t_9 = Tstrata_types_EvalError { f_0: t_8 };
r_19 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_9)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_10 = __f0.clone();
t_13 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(v_10, cp_11, cp_7, cp_12, a0);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_14 = __f0.clone();
r_18 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C0(v_14)) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_15 = __f0.clone();
t_16 = v_15.f_1.clone();
t_17 = Tstrata_types_EvalError { f_0: t_16 };
r_18 = Tstrata_types_Result_f9bc265d { v: Arc::new(__nm_Tstrata_types_Result_f9bc265d::C1(t_17)) };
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

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305(mut a0: Tstrata_kernel_expr_Scopes) -> Tstrata_kernel_model_core_tenant_rule_language_Env {
let mut t_0: Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> = (Arc::new(|_p0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>);
let mut t_1: Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> = (Arc::new(|_p0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>);
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_f9bc265d>>>>);
let mut t_3: Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5> = (Arc::new(|_p0: Arc<str>| -> Tstd_Option_c822ccc5 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5>);
let mut t_6: Arc<dyn Fn(u8) -> i64> = (Arc::new(|_p0: u8| -> i64 { __nm_trap() }) as Arc<dyn Fn(u8) -> i64>);
let mut t_9: Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a> = (Arc::new(|_p0: u8| -> Tstd_Option_ac72a09a { __nm_trap() }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_0 = k_strata_kernel_expr_Scopes_record_df66cd70(a0.clone());
t_1 = k_strata_kernel_expr_Scopes_follow_1bc7a87a(a0.clone());
t_2 = k_strata_kernel_expr_Scopes_ancestor_of_72f7317d(a0.clone());
t_3 = k_strata_kernel_expr_Scopes_param_16061c00(a0.clone());
t_6 = { let __c0 = a0.clone(); (Arc::new(move |_a0: u8| -> i64 { k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> i64>) };
t_9 = { let __c0 = a0.clone(); (Arc::new(move |_a0: u8| -> Tstd_Option_ac72a09a { k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>) };
t_10 = k_strata_kernel_expr_Scopes_has_role_138fd85a(a0);
return Tstrata_kernel_model_core_tenant_rule_language_Env { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_6, f_5: t_9, f_6: t_10 };
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_4(mut cp_5: Tstrata_kernel_expr_Scopes, mut a0: u8) -> i64 {
return k_strata_kernel_expr_Scopes_now_642f2c56(cp_5);
}

pub fn k_strata_kernel_expr_Scopes_as_env_0b7f4305_l_7(mut cp_8: Tstrata_kernel_expr_Scopes, mut a0: u8) -> Tstd_Option_ac72a09a {
return k_strata_kernel_expr_Scopes_principal_cc21cfb7(cp_8);
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_0(mut cp_65: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>> {
return { let __c0 = cp_65; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_1(mut cp_63: Tstrata_kernel_expr_Scopes, mut cp_64: Tstrata_types_Scope, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5> {
return { let __c0 = cp_63; let __c1 = a0; let __c2 = cp_64; (Arc::new(move |_a0: Tstrata_types_RecordId| -> Tstrata_types_Result_7ece02a5 { k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5>) };
}

pub fn k_strata_kernel_expr_Scopes_follow_1bc7a87a_l_2(mut cp_3: Tstrata_kernel_expr_Scopes, mut cp_6: Arc<str>, mut cp_10: Tstrata_types_Scope, mut a0: Tstrata_types_RecordId) -> Tstrata_types_Result_7ece02a5 {
let mut t_4: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_5: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_9: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_11: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut t_12: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut v_13: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_14: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_19: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_20: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_28: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_33: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut v_36: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_42: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_43: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut v_44: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_45: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_46: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut t_47: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
let mut r_48: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_52: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_53: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_54: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_55: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_56: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut v_57: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_60: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_61: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
let mut r_62: Tstrata_types_Result_7ece02a5 = Tstrata_types_Result_7ece02a5::__nm_zero();
t_4 = cp_3.f_0.clone();
t_5 = t_4.f_7.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
t_7 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" cannot be followed here")));
t_8 = Tstrata_types_EvalError { f_0: t_7 };
r_62 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_8)) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_9 = __f0.clone();
t_11 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(cp_3, cp_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_be7687be::C0 => {
t_12 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
r_61 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_12)) };
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
v_13 = __f0.clone();
t_14 = k_strata_kernel_model_FieldId_new_e8fb91f0(cp_6.clone());
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_15 = __f0.clone();
t_16 = v_13.f_0.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = v_9.f_0.clone();
t_19 = t_18.f_5.clone();
t_20 = t_19.f_1.clone();
t_21 = t_16.f_1.clone();
t_22 = k_std_map_get_72d7be2b_u(t_17, t_20, t_21);
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_23 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_24 = Tstrata_types_EvalError { f_0: t_23 };
r_56 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_24)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = v_25.f_2.clone();
t_28 = k_std_map_get_57f6cd71_u(t_26, t_27, v_15);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_29 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_30 = Tstrata_types_EvalError { f_0: t_29 };
r_55 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_30)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_2.clone();
t_33 = k_strata_kernel_types_FieldType_ref_target_01044950(t_32);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
t_34 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_35 = Tstrata_types_EvalError { f_0: t_34 };
r_54 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_35)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_36 = __f0.clone();
t_37 = v_36.f_2.clone();
if (t_37) != 0 {
t_38 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a reference")));
t_39 = Tstrata_types_EvalError { f_0: t_38 };
r_53 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_39)) };
} else {
t_40 = v_36.f_0.clone();
t_41 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(v_9, t_40, a0);
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_42 = __f0.clone();
{ let __nm_s = v_42;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_43 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
r_48 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_43)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_44 = __f0.clone();
t_45 = Tstrata_kernel_expr_Row { f_0: v_44 };
t_46 = k_strata_kernel_expr_Row_as_record_9b9f3838(t_45);
t_47 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_46)) };
r_48 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C0(t_47)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_48;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_49 = __f0.clone();
t_50 = v_49.f_1.clone();
t_51 = Tstrata_types_EvalError { f_0: t_50 };
r_52 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
r_54 = r_53;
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
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_56;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_57 = __f0.clone();
t_58 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_57);
t_59 = Tstrata_types_EvalError { f_0: t_58 };
r_60 = Tstrata_types_Result_7ece02a5 { v: Arc::new(__nm_Tstrata_types_Result_7ece02a5::C1(t_59)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
return r_62;
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<str>) -> u8 {
let mut t_2: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
t_2 = cp_1.f_0.clone();
t_6 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_Scopes_has_role_138fd85a_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_7 = t_2.f_6.clone();
t_8 = k_std_set_elements_7ed4fff1(t_7);
return k_std_array_any_223d1bcd_u(t_6, t_8);
}

pub fn k_strata_kernel_expr_Scopes_has_role_138fd85a_l_3(mut cp_5: Arc<str>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_4: Arc<str> = Arc::<str>::from("");
t_4 = a0.f_0.clone();
return __nm_seq(&*(t_4), &*(cp_5));
}

pub fn k_strata_kernel_expr_Scopes_new_c5fc776a(mut a0: Tstrata_kernel_expr_Env) -> Tstrata_kernel_expr_Scopes {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_2: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_3: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_5: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_6: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_7: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut t_8: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_10: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut r_11: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_3 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_kernel_expr_Row { f_0: v_1 };
r_3 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_2)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = a0.f_1.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_7 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_kernel_expr_Row { f_0: v_5 };
r_7 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_6)) };
}
_ => {
__nm_trap();
}
}
}
t_8 = a0.f_2.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_11 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_kernel_expr_Row { f_0: v_9 };
r_11 = Tstd_Option_be7687be { v: Arc::new(__nm_Tstd_Option_be7687be::C1(t_10)) };
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_expr_Scopes { f_0: a0, f_1: r_3, f_2: r_7, f_3: r_11 };
}

pub fn k_strata_kernel_expr_Scopes_now_642f2c56(mut a0: Tstrata_kernel_expr_Scopes) -> i64 {
let mut t_0: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_4.clone();
return t_1.f_0.clone();
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstd_Option_c822ccc5 { k_strata_kernel_expr_Scopes_param_16061c00_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_c822ccc5>) };
}

pub fn k_strata_kernel_expr_Scopes_param_16061c00_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Arc<str>) -> Tstd_Option_c822ccc5 {
let mut t_2: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = t_2.f_3.clone();
return k_std_map_get_ede6dc89_u(t_3, t_4, a0);
}

pub fn k_strata_kernel_expr_Scopes_principal_cc21cfb7(mut a0: Tstrata_kernel_expr_Scopes) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut r_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_5.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_0.clone();
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_3)) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70(mut a0: Tstrata_kernel_expr_Scopes) -> Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Scope| -> Tstd_Option_59b01493 { k_strata_kernel_expr_Scopes_record_df66cd70_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Scope) -> Tstd_Option_59b01493>) };
}

pub fn k_strata_kernel_expr_Scopes_record_df66cd70_l_0(mut cp_1: Tstrata_kernel_expr_Scopes, mut a0: Tstrata_types_Scope) -> Tstd_Option_59b01493 {
let mut t_2: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
let mut v_3: Tstrata_kernel_expr_Row = Tstrata_kernel_expr_Row::__nm_zero();
let mut t_4: Tstrata_kernel_model_core_tenant_rule_language_Record = Tstrata_kernel_model_core_tenant_rule_language_Record::__nm_zero();
let mut r_5: Tstd_Option_59b01493 = Tstd_Option_59b01493::__nm_zero();
t_2 = k_strata_kernel_expr_Scopes_row_7bb2817f_u(cp_1, a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_be7687be::C0 => {
r_5 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C0) };
}
__nm_Tstd_Option_be7687be::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_expr_Row_as_record_9b9f3838(v_3);
r_5 = Tstd_Option_59b01493 { v: Arc::new(__nm_Tstd_Option_59b01493::C1(t_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_Scopes_row_7bb2817f_u(mut a0: Tstrata_kernel_expr_Scopes, mut a1: Tstrata_types_Scope) -> Tstd_Option_be7687be {
let mut r_0: Tstd_Option_be7687be = Tstd_Option_be7687be::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_0 = a0.f_1.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_0 = a0.f_2.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_0 = a0.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>>) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(mut cp_43: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_43; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Arc<str>, mut a0: Arc<str>) -> Tstrata_types_Result_6525f067 {
let mut t_4: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_8: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_11: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_15: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_20: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_21: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut v_24: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut r_32: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_33: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_34: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_35: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_36: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut r_38: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_39: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_40: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_4 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(cp_3.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = cp_2.f_3.clone();
t_8 = k_std_map_get_72d7be2b_u(t_6, t_7, v_5.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_9 = __nm_cat(&*(Arc::<str>::from("unknown object type ")), &*(cp_3));
r_39 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_9)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_10 = __f0.clone();
t_11 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = v_10.f_2.clone();
t_15 = k_std_map_get_57f6cd71_u(t_13, t_14, v_12);
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_16 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(a0));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" of ")));
t_18 = __nm_cat(&*(t_17), &*(cp_3));
r_35 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_18)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_19 = __f0.clone();
t_20 = v_19.f_2.clone();
t_21 = k_strata_kernel_types_FieldType_ref_target_01044950(t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
t_22 = __nm_cat(&*(a0), &*(Arc::<str>::from(" is not a single reference to ")));
t_23 = __nm_cat(&*(t_22), &*(cp_3));
r_34 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_23)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_24.f_2.clone();
if (t_25) != 0 {
t_26 = __nm_cat(&*(a0), &*(Arc::<str>::from(" is not a single reference to ")));
t_27 = __nm_cat(&*(t_26), &*(cp_3));
r_33 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_27)) };
} else {
t_28 = v_24.f_0.clone();
t_29 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_28, v_5);
if (t_29) != 0 {
r_32 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
} else {
t_30 = __nm_cat(&*(a0), &*(Arc::<str>::from(" is not a single reference to ")));
t_31 = __nm_cat(&*(t_30), &*(cp_3));
r_32 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_31)) };
}
r_33 = r_32;
}
r_34 = r_33;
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
r_38 = r_35;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_36 = __f0.clone();
t_37 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_36);
r_38 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_37)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_39;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_40 = __f0.clone();
t_41 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_40);
r_42 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_41)) };
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(mut a0: Tstrata_kernel_expr_TypeEnv) -> Tstrata_kernel_model_core_tenant_rule_language_TypeEnv {
let mut t_0: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>> = (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>>);
let mut t_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Result_6525f067 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>);
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>>);
let mut t_3: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_4: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_0 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(a0.clone());
t_1 = k_strata_kernel_expr_TypeEnv_follow_98027282(a0.clone());
t_2 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(a0.clone());
t_3 = k_strata_kernel_expr_TypeEnv_has_param_49feff54(a0.clone());
t_4 = k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(a0);
return Tstrata_kernel_model_core_tenant_rule_language_TypeEnv { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e> { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>>) };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(mut cp_36: Tstrata_kernel_expr_TypeEnv, mut a0: Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e> {
return { let __c0 = cp_36; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_5281cd8e { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_5281cd8e>) };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Tstd_Option_ac72a09a, mut a0: Arc<str>) -> Tstrata_types_Result_5281cd8e {
let mut t_4: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_8: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_12: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_13: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_14: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_20: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_24: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut v_26: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_27: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_28: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_29: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_30: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut r_32: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_35: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
{ let __nm_s = cp_3;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_4 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = cp_2.f_0.clone();
t_8 = k_std_map_get_57f6cd71_u(t_6, t_7, v_5);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_9 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(a0));
r_13 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_9)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_2.clone();
t_12 = k_strata_kernel_expr_shape_of_type_4894fda3(t_11);
r_13 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_13;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_14 = __f0.clone();
t_15 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_14);
r_16 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_16;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_17 = __f0.clone();
t_18 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_2, v_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = v_19.f_2.clone();
t_24 = k_std_map_get_57f6cd71_u(t_22, t_23, v_21);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_25 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(a0));
r_29 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_25)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_2.clone();
t_28 = k_strata_kernel_expr_shape_of_type_4894fda3(t_27);
r_29 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_28)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_29;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_30 = __f0.clone();
t_31 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_30);
r_32 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_33 = __f0.clone();
r_34 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_33)) };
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

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<str>) -> Tstrata_types_Result_6525f067 {
let mut t_2: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_2 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_1, a0);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_3 = __f0.clone();
r_5 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_4 = __f0.clone();
r_5 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<str>) -> u8 {
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = cp_1.f_1.clone();
return k_std_set_has_d3ea80de_u(t_2, t_3, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<str>) -> u8 {
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
t_5 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_6 = cp_1.f_2.clone();
t_7 = k_std_set_elements_7ed4fff1(t_6);
return k_std_array_any_223d1bcd_u(t_5, t_7);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(mut cp_4: Arc<str>, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_3: Arc<str> = Arc::<str>::from("");
t_3 = a0.f_0.clone();
return __nm_seq(&*(t_3), &*(cp_4));
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<str>) -> Tstrata_types_Result_e536e12a {
let mut t_0: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_4: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_7: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_8: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_16: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_21: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_22: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_23: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_24: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_25: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = a0.f_0.clone();
t_4 = k_std_map_get_57f6cd71_u(t_2, t_3, v_1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_5 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(a1));
r_24 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_5)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_6 = __f0.clone();
x_7 = v_6.f_2.clone();
x_8 = k_strata_kernel_types_FieldType_ref_target_01044950(x_7);
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
t_9 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is not a single reference")));
r_23 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_9)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_2.clone();
if (t_11) != 0 {
t_12 = __nm_cat(&*(a1), &*(Arc::<str>::from(" is not a single reference")));
r_22 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_12)) };
} else {
t_13 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = v_10.f_0.clone();
t_16 = k_std_map_get_72d7be2b_u(t_13, t_14, t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_17 = v_10.f_0.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("unknown object type ")), &*(t_18));
r_21 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_19)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
}
r_23 = r_22;
}
_ => {
__nm_trap();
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
r_27 = r_24;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_25 = __f0.clone();
t_26 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_25);
r_27 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_26)) };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_expr_ancestor_missing_da576869_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_Expr, mut a2: Tstrata_types_Expr, mut a3: Tstrata_types_Expr, mut a4: Tstrata_kernel_expr_Env, mut a5: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: i64 = 0i64;
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_8: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: i64 = 0i64;
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: i64 = 0i64;
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_16: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_17: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: i64 = 0i64;
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: u8 = 0u8;
let mut v_24: i64 = 0i64;
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_27: u8 = 0u8;
let mut v_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_30: i64 = 0i64;
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_33: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_34: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_35: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_36: i64 = 0i64;
let mut v_37: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_39: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_40: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_41: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_43: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_44: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_45: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_47: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_48: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_49: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = k_strata_kernel_expr_eval_1a19cd7b_u(a0, a4.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_6 = __f0.clone();
x_7 = v_6;
t_8 = k_strata_kernel_expr_eval_1a19cd7b_u(a1, a4.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_11 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_12 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_13 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_14 = __f0.clone();
x_15 = v_14;
t_16 = k_strata_kernel_expr_eval_1a19cd7b_u(a2, a4.clone());
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_17 = __f0.clone();
{ let __nm_s = v_17;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_18 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_19 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_expr_eval_1a19cd7b_u(a3, a4);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_22 = __f0.clone();
{ let __nm_s = v_22;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_24 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_25 = __f0.clone();
t_26 = k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(a5, v_20, v_25, x_7, x_15);
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_27 = __f0.clone();
r_29 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_28 = __f0.clone();
r_29 = v_28.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_33 = r_29;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_30 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_31 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_32 = __f0.clone();
r_33 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_34 = __f0.clone();
r_35 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_35;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_36 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_37 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_38 = __f0.clone();
r_39 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_42 = __f0.clone();
r_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_46 = __f0.clone();
r_47 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_48 = __f0.clone();
r_49 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_expr_ancestor_walk_40ecc9ea_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Arc<str>, mut a2: Arc<str>, mut a3: Tstrata_types_RecordId, mut a4: Tstrata_types_RecordId) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_2: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut v_5: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_9: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_10: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_14: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_model_FieldId_new_e8fb91f0(a2);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_3 = __f0.clone();
t_4 = k_std_set_empty_dda9c184();
r_9 = k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(v_3, v_1, a3, a0, t_4, a4, 0u32);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_5 = __f0.clone();
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_7 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_5);
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, t_7);
r_9 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_9;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_10 = __f0.clone();
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_12 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_10);
t_13 = k_strata_kernel_intent_DomainError_new_996df661_u(t_11, t_12);
r_14 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_expr_ancestor_walk_loop0_b386aefe_u(mut a0: Tstrata_types_FieldId, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId, mut a3: Tstrata_kernel_rules_Lookup, mut a4: Tstd_Set_bfa29576, mut a5: Tstrata_types_RecordId, mut a6: u32) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: u8 = 0u8;
let mut t_1: u32 = 0u32;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: u32 = 0u32;
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut x_18: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut t_19: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_20: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_21: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_23: u8 = 0u8;
let mut t_24: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_32: i64 = 0i64;
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_50: i64 = 0i64;
let mut t_51: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_59: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_60: u32 = 0u32;
let mut v_61: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_62: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_70: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_71: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_74: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_75: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut r_76: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut tcp_a0: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut tcp_a1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut tcp_a2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut tcp_a3: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut tcp_a4: Tstd_Set_bfa29576 = Tstd_Set_bfa29576::__nm_zero();
let mut tcp_a5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut tcp_a6: u32 = 0u32;
'l_tail: loop {
__nm_tick("strata.kernel.expr.ancestor_walk/loop0");
t_0 = k_strata_types_RecordId_eq_5262f089_u(a5.clone(), a2.clone());
if (t_0) != 0 {
r_76 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(1u8)) };
} else {
t_1 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_2 = (((a6) == (t_1)) as u8);
if (t_2) != 0 {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_4 = k_strata_kernel_limits_MAX_ANCESTOR_HOPS_4f3bc53f(0u8);
t_5 = __nm_bofu(((t_4) as u128));
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(&*(Arc::<str>::from("ancestor_of: the walk is longer than ")), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" hops")));
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_8);
r_75 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_9)) };
} else {
t_10 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_11 = k_std_set_has_4921f2be_u(t_10, a4.clone(), a5.clone());
if (t_11) != 0 {
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_13 = a0.f_0.clone();
t_14 = __nm_cat(&*(Arc::<str>::from("ancestor_of: the references through ")), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(" form a cycle")));
t_16 = k_strata_kernel_intent_DomainError_new_996df661_u(t_12, t_15);
r_74 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_16)) };
} else {
t_17 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_18 = k_std_set_insert_52a42234_u(t_17, a4, a5.clone());
t_19 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a3.clone(), a1.clone(), a5);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_20 = __f0.clone();
{ let __nm_s = v_20;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_71 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_21 = __f0.clone();
x_22 = k_strata_kernel_state_Record_get_4ef205d7_u(v_21, a0.clone());
{ let __nm_s = x_22.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_23 = __f0.clone();
t_24 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_25 = a0.f_0.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" holds ")));
t_28 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_29 = __nm_cat(&*(t_27), &*(t_28));
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(", not a reference")));
t_31 = k_strata_kernel_intent_DomainError_new_996df661_u(t_24, t_30);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_31)) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_32 = __f0.clone();
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_34 = a0.f_0.clone();
t_35 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(" holds ")));
t_37 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_38 = __nm_cat(&*(t_36), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(", not a reference")));
t_40 = k_strata_kernel_intent_DomainError_new_996df661_u(t_33, t_39);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_40)) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_41 = __f0.clone();
t_42 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_43 = a0.f_0.clone();
t_44 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_43));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from(" holds ")));
t_46 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_47 = __nm_cat(&*(t_45), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(", not a reference")));
t_49 = k_strata_kernel_intent_DomainError_new_996df661_u(t_42, t_48);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_49)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_50 = __f0.clone();
t_51 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_52 = a0.f_0.clone();
t_53 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_52));
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from(" holds ")));
t_55 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_56 = __nm_cat(&*(t_54), &*(t_55));
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(", not a reference")));
t_58 = k_strata_kernel_intent_DomainError_new_996df661_u(t_51, t_57);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_58)) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_59 = __f0.clone();
t_60 = (a6).wrapping_add(1u32);
if ((((t_60) < (a6)) as u8)) != 0 {
__nm_fail("strata.kernel.expr.ancestor_walk/loop0", &*(Arc::<str>::from("u32 overflow")));
} else {
}
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = a3;
tcp_a4 = x_18;
tcp_a5 = v_59;
tcp_a6 = t_60;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
a4 = tcp_a4;
a5 = tcp_a5;
a6 = tcp_a6;
continue 'l_tail;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_61 = __f0.clone();
t_62 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_63 = a0.f_0.clone();
t_64 = __nm_cat(&*(Arc::<str>::from("ancestor_of: ")), &*(t_63));
t_65 = __nm_cat(&*(t_64), &*(Arc::<str>::from(" holds ")));
t_66 = k_strata_kernel_debug_types_Value_e585e563(x_22);
t_67 = __nm_cat(&*(t_65), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(", not a reference")));
t_69 = k_strata_kernel_intent_DomainError_new_996df661_u(t_62, t_68);
r_70 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_72 = __f0.clone();
r_73 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
r_75 = r_74;
}
r_76 = r_75;
}
return r_76;
}
}

pub fn k_strata_kernel_expr_eval_1a19cd7b_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_862bda5f {
let mut t_0: Tstrata_kernel_expr_Scopes = Tstrata_kernel_expr_Scopes::__nm_zero();
let mut t_1: Tstrata_kernel_model_core_tenant_rule_language_Env = Tstrata_kernel_model_core_tenant_rule_language_Env::__nm_zero();
t_0 = k_strata_kernel_expr_Scopes_new_c5fc776a(a1);
t_1 = k_strata_kernel_expr_Scopes_as_env_0b7f4305(t_0);
return k_strata_kernel_model_core_tenant_rule_lan_7c8a1c9c_u(a0, t_1);
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env, mut a2: Tstrata_kernel_rules_Lookup) -> Tstd_Option_d7d56b19 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_7: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: u32 = 0u32;
let mut t_17: u8 = 0u8;
let mut t_25: Arc<dyn Fn(u32) -> u8> = (Arc::new(|_p0: u32| -> u8 { __nm_trap() }) as Arc<dyn Fn(u32) -> u8>);
let mut r_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut x_30: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_31: u8 = 0u8;
let mut v_32: i64 = 0i64;
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut v_34: i64 = 0i64;
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_39: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_40: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_42: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_45: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_46: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_47: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_48: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_49: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_50: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_51: u8 = 0u8;
let mut t_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_53: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_54: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_55: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_56: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_57: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_58: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_60: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_61: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut r_62: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_63: Arc<str> = Arc::<str>::from("");
let mut v_64: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_67: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_68: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut v_73: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_74: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_75: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_77: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut v_82: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_83: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_84: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_87: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_88: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_89: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_92: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_93: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_94: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_100: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_101: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_102: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_106: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_107: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_108: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_113: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_115: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_116: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_117: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_118: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_119: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_120: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_122: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_123: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_124: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_125: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_126: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_127: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_128: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_129: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_130: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_133: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_134: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_135: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_138: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_139: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_140: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_141: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_144: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_145: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_146: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_147: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_148: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_149: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut tcp_a1: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut tcp_a2: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.expr.first_missing");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
{ let __nm_s = v_3;
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
r_6 = a1.f_0.clone();
}
__nm_Tstrata_types_Scope::C1 => {
r_6 = a1.f_1.clone();
}
__nm_Tstrata_types_Scope::C2 => {
r_6 = a1.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_6;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_62 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_7 = __f0.clone();
x_8 = Tstrata_types_FieldId { f_0: v_4.clone() };
t_9 = k_std_str_char_len_96e96389(v_4.clone());
t_10 = Big::S(1i64);
t_11 = __nm_blt(t_9, t_10);
if (t_11) != 0 {
r_28 = 0u8;
} else {
t_12 = Big::S(64i64);
t_13 = k_std_str_char_len_96e96389(v_4.clone());
t_14 = __nm_blt(t_12, t_13);
if (t_14) != 0 {
r_27 = 0u8;
} else {
t_15 = Big::S(0i64);
t_16 = k_std_str_char_at_1cb2f1fd_u(v_4.clone(), t_15);
t_17 = k_std_char_is_ascii_lower_bf9a6c9e(t_16);
if (t_17) != 0 {
t_25 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_expr_first_missing_b7eaeee1_u_l_18(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_26 = k_std_str_all_chars_2cab6ee1_u(v_4, t_25);
} else {
r_26 = 0u8;
}
r_27 = r_26;
}
r_28 = r_27;
}
t_29 = ((r_28) ^ (1u8));
if (t_29) != 0 {
r_61 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
} else {
x_30 = k_strata_kernel_state_Record_get_4ef205d7_u(v_7.clone(), x_8.clone());
{ let __nm_s = x_30;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_31 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_32 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_33 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_34 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_35 = __f0.clone();
x_36 = v_35;
t_37 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_38 = a2.f_0.clone();
t_39 = t_38.f_5.clone();
t_40 = t_39.f_1.clone();
t_41 = v_7.f_1.clone();
t_42 = k_std_map_get_72d7be2b_u(t_37, t_40, t_41);
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_46 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_43 = __f0.clone();
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_45 = v_43.f_2.clone();
r_46 = k_std_map_get_57f6cd71_u(t_44, t_45, x_8);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_46;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_49 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_47 = __f0.clone();
t_48 = v_47.f_2.clone();
r_49 = k_strata_kernel_types_FieldType_ref_target_01044950(t_48);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_49;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_58 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_50 = __f0.clone();
t_51 = v_50.f_2.clone();
if (t_51) != 0 {
r_57 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
} else {
t_52 = v_50.f_0.clone();
t_53 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a2, t_52, x_36);
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_54 = __f0.clone();
r_56 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_55 = __f0.clone();
r_56 = v_55.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
r_57 = r_56;
}
r_58 = r_57;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_59 = __f0.clone();
r_60 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
r_149 = r_62;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_63 = __f0.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C4 => {
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_64 = __f0.clone();
r_149 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_65 = __f0.clone();
tcp_a0 = v_65;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_66 = __f0.clone();
t_67 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_68 = t_67;
t_70 = 0u64;
t_71 = (v_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.expr.first_missing");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = v_66[__nm_ix(t_70)].clone();
{ let __nm_s = t_68.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_74 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_69, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_73 = __f0.clone();
r_74 = t_68;
}
_ => {
__nm_trap();
}
}
}
t_68 = r_74;
t_70 = (t_70).wrapping_add(1u64);
}
r_149 = t_68;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_75 = __f0.clone();
t_76 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_77 = t_76;
t_79 = 0u64;
t_80 = (v_75.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.expr.first_missing");
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = v_75[__nm_ix(t_79)].clone();
{ let __nm_s = t_77.clone();
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_83 = k_strata_kernel_expr_first_missing_b7eaeee1_u(t_78, a1.clone(), a2.clone());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_82 = __f0.clone();
r_83 = t_77;
}
_ => {
__nm_trap();
}
}
}
t_77 = r_83;
t_79 = (t_79).wrapping_add(1u64);
}
r_149 = t_77;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
t_87 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_85, a1.clone(), a2.clone());
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_86;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_88 = __f0.clone();
r_89 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_88)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_89;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
t_92 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_90, a1.clone(), a2.clone());
{ let __nm_s = t_92;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_91;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_93 = __f0.clone();
r_94 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_93)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_94;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_95 = __f0.clone();
tcp_a0 = v_95;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_96 = __f0.clone();
tcp_a0 = v_96;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_97 = __f0.clone();
tcp_a0 = v_97;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
t_100 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_98, a1.clone(), a2.clone());
{ let __nm_s = t_100;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_99;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_101 = __f0.clone();
r_102 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_101)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_102;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_103 = __f0.clone();
v_104 = __f1.clone();
t_105 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_103, a1.clone(), a2.clone());
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_104;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_106 = __f0.clone();
r_107 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_107;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_108 = __f0.clone();
tcp_a0 = v_108;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_109 = __f0.clone();
tcp_a0 = v_109;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_110 = __f0.clone();
tcp_a0 = v_110;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_111 = __f0.clone();
v_112 = __f1.clone();
v_113 = __f2.clone();
v_114 = __f3.clone();
t_115 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_111.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_115;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_116 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_112.clone(), a1.clone(), a2.clone());
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_118 = k_strata_kernel_expr_ancestor_missing_da576869_u(v_111, v_112, v_113, v_114, a1, a2);
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_117 = __f0.clone();
r_118 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_117)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_118;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_119 = __f0.clone();
r_120 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_119)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_120;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_121 = __f0.clone();
v_122 = __f1.clone();
v_123 = __f2.clone();
t_124 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_121, a1.clone(), a2.clone());
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_125 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_122, a1.clone(), a2.clone());
{ let __nm_s = t_125;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_123;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_126 = __f0.clone();
r_127 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_126)) };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_127;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_128 = __f0.clone();
r_129 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_128)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_129;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
v_132 = __f2.clone();
t_133 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_131, a1.clone(), a2.clone());
{ let __nm_s = t_133;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_132;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_134 = __f0.clone();
r_135 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_134)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_135;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_136 = __f0.clone();
v_137 = __f1.clone();
t_138 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_136, a1.clone(), a2.clone());
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_137;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_139 = __f0.clone();
r_140 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_139)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_140;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_141 = __f0.clone();
v_142 = __f1.clone();
tcp_a0 = v_142;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_143 = __f0.clone();
v_144 = __f1.clone();
t_145 = k_strata_kernel_expr_first_missing_b7eaeee1_u(v_143, a1.clone(), a2.clone());
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
tcp_a0 = v_144;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_146 = __f0.clone();
r_147 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(v_146)) };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_147;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_148 = __f0.clone();
tcp_a0 = v_148;
tcp_a1 = a1;
tcp_a2 = a2;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_149;
}
}

pub fn k_strata_kernel_expr_first_missing_b7eaeee1_u_l_18(mut a0: u32) -> u8 {
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
t_19 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_19) != 0 {
r_24 = 1u8;
} else {
t_20 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_20) != 0 {
r_23 = 1u8;
} else {
t_21 = k_std_char_code_b1b749bb(a0);
t_22 = Big::S(95i64);
r_23 = __nm_beq(t_21, t_22);
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_expr_missing_d44c9965_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_expr_Env) -> Tstd_Option_d7d56b19 {
let mut t_0: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut v_1: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut r_2: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
t_0 = a1.f_7.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_af2ab5ca::C0 => {
r_2 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
}
__nm_Tstd_Option_af2ab5ca::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_kernel_expr_first_missing_b7eaeee1_u(a0, a1, v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3(mut a0: Tstrata_types_FieldType) -> Tstrata_types_Shape {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_expr_system_attribute_0b598687_u(mut a0: Tstrata_types_Record, mut a1: Arc<str>) -> Tstd_Option_c822ccc5 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u64 = 0u64;
let mut t_5: i64 = 0i64;
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_9: i64 = 0i64;
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_13: i64 = 0i64;
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut r_19: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_20: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_21: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_22: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_23: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_24: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
t_0 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$id")));
if (t_0) != 0 {
t_1 = a0.f_0.clone();
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_1)) };
r_24 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_2)) };
} else {
t_3 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$version")));
if (t_3) != 0 {
t_4 = a0.f_2.clone();
t_5 = ((t_4) as i64);
t_6 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_5)) };
r_23 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_6)) };
} else {
t_7 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$created_at")));
if (t_7) != 0 {
t_8 = a0.f_4.clone();
t_9 = t_8.f_0.clone();
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_9)) };
r_22 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_10)) };
} else {
t_11 = __nm_seq(&*(a1.clone()), &*(Arc::<str>::from("$updated_at")));
if (t_11) != 0 {
t_12 = a0.f_5.clone();
t_13 = t_12.f_0.clone();
t_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_13)) };
r_21 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(t_14)) };
} else {
t_15 = __nm_seq(&*(a1), &*(Arc::<str>::from("$created_by")));
if (t_15) != 0 {
t_16 = a0.f_3.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_17 = __f0.clone();
t_18 = v_17.f_0.clone();
r_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(r_19)) };
} else {
r_20 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
r_21 = r_20;
}
r_22 = r_21;
}
r_23 = r_22;
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_std_str_trim_f3b21b62(a1.clone());
t_1 = __nm_bofu(((__nm_sblen(&*(t_0))) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("a hold names the capability its approver needs"))) };
} else {
t_4 = k_strata_kernel_capabilities_is_product_fo_509ee255(a1.clone());
t_5 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a1.clone());
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_4) & (t_6));
if (t_7) != 0 {
t_8 = __nm_cat(&*(Arc::<str>::from("capability ")), &*(a1));
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(" is neither a platform capability nor declared in the tenant")));
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_9)) };
} else {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_11 = r_10;
}
return r_11;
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

pub fn k_strata_kernel_ledger_LEDGER_POST_67b6508e(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-post");
}

pub fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-read");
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

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerLimit, mut a2: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_13: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_27: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_41: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut r_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Big = Big::default();
let mut t_56: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Big = Big::default();
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut r_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_72: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_73: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_74: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_75: i64 = 0i64;
let mut t_76: i64 = 0i64;
let mut t_77: u8 = 0u8;
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: i64 = 0i64;
let mut t_84: Big = Big::default();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: i64 = 0i64;
let mut t_89: Big = Big::default();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut r_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_97: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_98: i64 = 0i64;
let mut t_99: Big = Big::default();
let mut t_100: i64 = 0i64;
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: u8 = 0u8;
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: i64 = 0i64;
let mut t_110: Big = Big::default();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut r_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_116: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_117: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_118: i64 = 0i64;
let mut t_119: Big = Big::default();
let mut t_120: i64 = 0i64;
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: u8 = 0u8;
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: i64 = 0i64;
let mut t_130: Big = Big::default();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut r_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_135: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_138: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_139: u64 = 0u64;
let mut r_140: u8 = 0u8;
let mut t_141: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut v_142: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_143: u8 = 0u8;
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_147: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut r_151: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_153: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_154: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_155: u8 = 0u8;
let mut t_156: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_157: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_158: u8 = 0u8;
let mut t_159: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_160: u64 = 0u64;
let mut r_161: u8 = 0u8;
let mut t_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_165: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut r_169: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_170: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_171: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_172: u8 = 0u8;
let mut r_173: u8 = 0u8;
let mut t_174: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_175: u64 = 0u64;
let mut r_176: u8 = 0u8;
let mut t_177: u8 = 0u8;
let mut t_178: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_179: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut r_183: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_184: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_1 = Arc::new(Vec::<Arc<str>>::new());
t_2 = a1.f_0.clone();
t_3 = t_2.f_0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(": unknown ledger unit ")));
t_6 = a1.f_0.clone();
t_7 = t_6.f_0.clone();
t_8 = __nm_cat(&*(t_5), &*(t_7));
t_9 = { let mut __t = t_1; let __v = t_8; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
r_184 = k_std_array_concat_2da9cacc_u(a2, t_9);
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_12 = v_10.f_0.clone();
t_13 = a1.f_0.clone();
t_14 = k_std_map_has_cccebae6_u(t_11, t_12, t_13);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = Arc::new(Vec::<Arc<str>>::new());
t_17 = a1.f_0.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(": unknown ledger unit ")));
t_21 = a1.f_0.clone();
t_22 = t_21.f_0.clone();
t_23 = __nm_cat(&*(t_20), &*(t_22));
r_24 = { let mut __t = t_16; let __v = t_23; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_24 = Arc::new(Vec::<Arc<str>>::new());
}
t_25 = k_std_array_concat_2da9cacc_u(a2, r_24);
t_26 = a1.f_1.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
t_27 = a1.f_6.clone();
t_28 = k_strata_kernel_ledger_scope_text_dc8db58d(t_27);
t_29 = __nm_seq(&*(t_28), &*(Arc::<str>::from("")));
t_30 = ((t_29) ^ (1u8));
if (t_30) != 0 {
t_31 = Arc::new(Vec::<Arc<str>>::new());
t_32 = a1.f_0.clone();
t_33 = t_32.f_0.clone();
t_34 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_33));
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(": a limit of a unit names no scope")));
r_36 = { let mut __t = t_31; let __v = t_35; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_36 = Arc::new(Vec::<Arc<str>>::new());
}
r_53 = r_36;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_37 = __f0.clone();
{ let __nm_s = v_37;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_38 = __f0.clone();
r_52 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_39 = __f0.clone();
t_40 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_41 = v_10.f_1.clone();
t_42 = k_std_map_has_b0354769_u(t_40, t_41, v_39.clone());
t_43 = ((t_42) ^ (1u8));
if (t_43) != 0 {
t_44 = Arc::new(Vec::<Arc<str>>::new());
t_45 = a1.f_0.clone();
t_46 = t_45.f_0.clone();
t_47 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(": unknown ledger pool ")));
t_49 = v_39.f_0.clone();
t_50 = __nm_cat(&*(t_48), &*(t_49));
r_51 = { let mut __t = t_44; let __v = t_50; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_51 = Arc::new(Vec::<Arc<str>>::new());
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
t_54 = k_std_array_concat_2da9cacc_u(t_25, r_53);
t_55 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_56 = a1.f_6.clone();
t_57 = k_strata_kernel_ledger_scope_text_dc8db58d(t_56);
t_58 = __nm_bofu(((__nm_sblen(&*(t_57))) as u128));
t_59 = __nm_blt(t_55, t_58);
if (t_59) != 0 {
t_60 = Arc::new(Vec::<Arc<str>>::new());
t_61 = a1.f_0.clone();
t_62 = t_61.f_0.clone();
t_63 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(": a scope is at most ")));
t_65 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_66 = __nm_bdec(t_65);
t_67 = __nm_cat(&*(t_64), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(" bytes")));
r_69 = { let mut __t = t_60; let __v = t_68; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_69 = Arc::new(Vec::<Arc<str>>::new());
}
t_70 = k_std_array_concat_2da9cacc_u(t_54, r_69);
t_71 = a1.f_2.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_94 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_72 = __f0.clone();
t_73 = a1.f_3.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_93 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_74 = __f0.clone();
t_75 = v_74.f_0.clone();
t_76 = v_72.f_0.clone();
t_77 = (((t_75) < (t_76)) as u8);
if (t_77) != 0 {
t_78 = Arc::new(Vec::<Arc<str>>::new());
t_79 = a1.f_0.clone();
t_80 = t_79.f_0.clone();
t_81 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(": the floor ")));
t_83 = v_72.f_0.clone();
t_84 = __nm_bofs(((t_83) as i128));
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(&*(t_82), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(" is above the cap ")));
t_88 = v_74.f_0.clone();
t_89 = __nm_bofs(((t_88) as i128));
t_90 = __nm_bdec(t_89);
t_91 = __nm_cat(&*(t_87), &*(t_90));
r_92 = { let mut __t = t_78; let __v = t_91; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_92 = Arc::new(Vec::<Arc<str>>::new());
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
t_95 = k_std_array_concat_2da9cacc_u(t_70, r_94);
t_96 = a1.f_2.clone();
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_115 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_97 = __f0.clone();
t_98 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_99 = __nm_bofs(((t_98) as i128));
t_100 = v_97.f_0.clone();
t_101 = __nm_bofs(((t_100) as i128));
t_102 = k_std_int_abs_033b994f(t_101);
t_103 = __nm_blt(t_99, t_102);
if (t_103) != 0 {
t_104 = Arc::new(Vec::<Arc<str>>::new());
t_105 = a1.f_0.clone();
t_106 = t_105.f_0.clone();
t_107 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(": ")));
t_109 = v_97.f_0.clone();
t_110 = __nm_bofs(((t_109) as i128));
t_111 = __nm_bdec(t_110);
t_112 = __nm_cat(&*(t_108), &*(t_111));
t_113 = __nm_cat(&*(t_112), &*(Arc::<str>::from(" is outside the range of an amount")));
r_114 = { let mut __t = t_104; let __v = t_113; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_114 = Arc::new(Vec::<Arc<str>>::new());
}
r_115 = r_114;
}
_ => {
__nm_trap();
}
}
}
t_116 = a1.f_3.clone();
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_135 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_119 = __nm_bofs(((t_118) as i128));
t_120 = v_117.f_0.clone();
t_121 = __nm_bofs(((t_120) as i128));
t_122 = k_std_int_abs_033b994f(t_121);
t_123 = __nm_blt(t_119, t_122);
if (t_123) != 0 {
t_124 = Arc::new(Vec::<Arc<str>>::new());
t_125 = a1.f_0.clone();
t_126 = t_125.f_0.clone();
t_127 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_126));
t_128 = __nm_cat(&*(t_127), &*(Arc::<str>::from(": ")));
t_129 = v_117.f_0.clone();
t_130 = __nm_bofs(((t_129) as i128));
t_131 = __nm_bdec(t_130);
t_132 = __nm_cat(&*(t_128), &*(t_131));
t_133 = __nm_cat(&*(t_132), &*(Arc::<str>::from(" is outside the range of an amount")));
r_134 = { let mut __t = t_124; let __v = t_133; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_134 = Arc::new(Vec::<Arc<str>>::new());
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
t_136 = k_std_array_concat_2da9cacc_u(r_115, r_135);
t_137 = k_std_array_concat_2da9cacc_u(t_95, t_136);
t_138 = a1.f_4.clone();
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_140 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_139 = __f0.clone();
r_140 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_141 = a1.f_5.clone();
{ let __nm_s = t_141;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_143 = 0u8;
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_142 = __f0.clone();
r_143 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_144 = k_std_eq_bool_1051e979_u(r_140, r_143);
t_145 = ((t_144) ^ (1u8));
if (t_145) != 0 {
t_146 = Arc::new(Vec::<Arc<str>>::new());
t_147 = a1.f_0.clone();
t_148 = t_147.f_0.clone();
t_149 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_148));
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(": a cap per period needs its period, and a period its cap")));
r_151 = { let mut __t = t_146; let __v = t_150; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_151 = Arc::new(Vec::<Arc<str>>::new());
}
t_152 = k_std_array_concat_2da9cacc_u(t_137, r_151);
t_153 = a1.f_2.clone();
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_155 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_154 = __f0.clone();
r_155 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_156 = a1.f_3.clone();
{ let __nm_s = t_156;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_158 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_157 = __f0.clone();
r_158 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_159 = a1.f_4.clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_161 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_160 = __f0.clone();
r_161 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_162 = ((r_158) & (r_161));
t_163 = ((r_155) & (t_162));
if (t_163) != 0 {
t_164 = Arc::new(Vec::<Arc<str>>::new());
t_165 = a1.f_0.clone();
t_166 = t_165.f_0.clone();
t_167 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_166));
t_168 = __nm_cat(&*(t_167), &*(Arc::<str>::from(": sets no limit")));
r_169 = { let mut __t = t_164; let __v = t_168; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_169 = Arc::new(Vec::<Arc<str>>::new());
}
t_170 = k_std_array_concat_2da9cacc_u(t_152, r_169);
t_171 = a1.f_7.clone();
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_173 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_172 = __f0.clone();
r_173 = v_172;
}
_ => {
__nm_trap();
}
}
}
t_174 = a1.f_4.clone();
{ let __nm_s = t_174;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_176 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_175 = __f0.clone();
r_176 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_177 = ((r_173) & (r_176));
if (t_177) != 0 {
t_178 = Arc::new(Vec::<Arc<str>>::new());
t_179 = a1.f_0.clone();
t_180 = t_179.f_0.clone();
t_181 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_180));
t_182 = __nm_cat(&*(t_181), &*(Arc::<str>::from(": counts additions only, which needs a cap per period (WG-5598)")));
r_183 = { let mut __t = t_178; let __v = t_182; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_183 = Arc::new(Vec::<Arc<str>>::new());
}
r_184 = k_std_array_concat_2da9cacc_u(t_170, r_183);
}
_ => {
__nm_trap();
}
}
}
return r_184;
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
let mut t_12: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a2.f_2.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
r_16 = a3;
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
r_15 = { let mut __t = a3; let __v = t_11; __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
} else {
t_12 = a0.f_1.clone();
t_13 = Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
t_14 = { let mut __t = t_13; let __v = a1.clone(); __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
r_15 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u(t_12, v_1.clone(), a1, v_1.clone(), t_14, a3);
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u(mut a0: Tstd_Map_19741f96, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerPoolName, mut a3: Tstrata_types_LedgerPoolName, mut a4: Arc<Vec<Tstrata_types_LedgerPoolName>>, mut a5: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>);
let mut t_10: u8 = 0u8;
let mut x_11: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_13: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Big = Big::default();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Big = Big::default();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_28: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_29: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Big = Big::default();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Big = Big::default();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_44: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_47: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut tcp_a0: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut tcp_a1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a2: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a4: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut tcp_a5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.ledger.pool_parent_problems/loop0");
t_0 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a3.clone(), a2.clone());
if (t_0) != 0 {
t_1 = a2.f_0.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("ledger pool ")), &*(t_1));
t_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(": account-cycle: the parent ")));
t_4 = a1.f_0.clone();
t_5 = __nm_cat(&*(t_3), &*(t_4));
t_6 = __nm_cat(&*(t_5), &*(Arc::<str>::from(" would make the pool its own ancestor")));
r_48 = { let mut __t = a5; let __v = t_6; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
t_9 = { let __c0 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_10 = k_std_array_any_30dea2ad_u(t_9, a4.clone());
if (t_10) != 0 {
r_47 = a5;
} else {
x_11 = { let mut __t = a4; let __v = a3.clone(); __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
t_12 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_9b4ae5b4_u(t_12, a0.clone(), a3);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_3b4505b3::C0 => {
t_14 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_15 = __nm_bofu((((x_11.len() as u64)) as u128));
t_16 = __nm_blt(t_14, t_15);
if (t_16) != 0 {
t_17 = a2.f_0.clone();
t_18 = __nm_cat(&*(Arc::<str>::from("ledger pool ")), &*(t_17));
t_19 = __nm_cat(&*(t_18), &*(Arc::<str>::from(": account-depth: ")));
t_20 = __nm_bofu((((x_11.len() as u64)) as u128));
t_21 = __nm_bdec(t_20);
t_22 = __nm_cat(&*(t_19), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" pools in a chain of parents is more than the maximum of ")));
t_24 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_25 = __nm_bdec(t_24);
t_26 = __nm_cat(&*(t_23), &*(t_25));
r_27 = { let mut __t = a5; let __v = t_26; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
r_27 = a5;
}
r_46 = r_27;
}
__nm_Tstd_Option_3b4505b3::C1(__f0) => {
v_28 = __f0.clone();
t_29 = v_28.f_2.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
t_30 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_31 = __nm_bofu((((x_11.len() as u64)) as u128));
t_32 = __nm_blt(t_30, t_31);
if (t_32) != 0 {
t_33 = a2.f_0.clone();
t_34 = __nm_cat(&*(Arc::<str>::from("ledger pool ")), &*(t_33));
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(": account-depth: ")));
t_36 = __nm_bofu((((x_11.len() as u64)) as u128));
t_37 = __nm_bdec(t_36);
t_38 = __nm_cat(&*(t_35), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(" pools in a chain of parents is more than the maximum of ")));
t_40 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_41 = __nm_bdec(t_40);
t_42 = __nm_cat(&*(t_39), &*(t_41));
r_43 = { let mut __t = a5; let __v = t_42; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
r_43 = a5;
}
r_45 = r_43;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_44 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_44;
tcp_a4 = x_11;
tcp_a5 = a5;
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
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
r_48 = r_47;
}
return r_48;
}
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_l_7(mut cp_8: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> u8 {
return k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a0, cp_8);
}

pub fn k_strata_kernel_ledger_scope_text_dc8db58d(mut a0: Tstd_Option_19a690c6) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_1: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_1 = Arc::<str>::from("");
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0.clone();
r_1 = v_0.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
return r_1;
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

pub fn k_strata_kernel_operations_children_211c9cc2(mut a0: Tstrata_types_Expr) -> Arc<Vec<Tstrata_types_Expr>> {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_12: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_13: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_18: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_53: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_64: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_73: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C4 => {
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C5 => {
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0.clone();
r_73 = Arc::new(Vec::<Tstrata_types_Expr>::new());
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0.clone();
t_9 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_9; let __v = v_8; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_10 = __f0.clone();
r_73 = v_10;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_11 = __f0.clone();
r_73 = v_11;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
v_14 = __f2.clone();
t_15 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_16 = { let mut __t = t_15; let __v = v_13; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_16; let __v = v_14; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
t_19 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_20 = { let mut __t = t_19; let __v = v_17; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_20; let __v = v_18; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_21 = __f0.clone();
t_22 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_22; let __v = v_21; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_23 = __f0.clone();
t_24 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_24; let __v = v_23; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_25 = __f0.clone();
t_26 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_26; let __v = v_25; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
t_29 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_30 = { let mut __t = t_29; let __v = v_27; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_30; let __v = v_28; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_31 = __f0.clone();
v_32 = __f1.clone();
t_33 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_34 = { let mut __t = t_33; let __v = v_31; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_34; let __v = v_32; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_35 = __f0.clone();
t_36 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_36; let __v = v_35; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_37 = __f0.clone();
t_38 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_38; let __v = v_37; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_39 = __f0.clone();
t_40 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_40; let __v = v_39; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
v_44 = __f3.clone();
t_45 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_46 = { let mut __t = t_45; let __v = v_41; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = v_42; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_48 = { let mut __t = t_47; let __v = v_43; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_48; let __v = v_44; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
t_52 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_53 = { let mut __t = t_52; let __v = v_49; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_54 = { let mut __t = t_53; let __v = v_50; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_54; let __v = v_51; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
v_57 = __f2.clone();
t_58 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_59 = { let mut __t = t_58; let __v = v_56; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_59; let __v = v_57; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
t_62 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_63 = { let mut __t = t_62; let __v = v_60; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_63; let __v = v_61; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
t_66 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_66; let __v = v_65; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
t_69 = Arc::new(Vec::<Tstrata_types_Expr>::new());
t_70 = { let mut __t = t_69; let __v = v_67; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_70; let __v = v_68; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_71 = __f0.clone();
t_72 = Arc::new(Vec::<Tstrata_types_Expr>::new());
r_73 = { let mut __t = t_72; let __v = v_71; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_73;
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

pub fn k_strata_kernel_rules_Lookup_record_8d5eac75_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId) -> Tstrata_types_Result_0fb4ac60 {
let mut x_0: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_1: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_6: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
x_0 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(a1.clone(), a2.clone())) };
t_1 = a0.f_1.clone();
t_2 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_state_TenantState_record_0f3416b9_u(t_3, a1, a2);
r_6 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_4)) };
} else {
t_5 = k_strata_kernel_rules_insufficient_f1fa08ec(x_0);
r_6 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(t_5)) };
}
return r_6;
}

pub fn k_strata_kernel_rules_Subject_record_2546f624(mut a0: Tstrata_kernel_rules_Subject) -> Tstd_Option_f8e46209 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_1: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_2 = a0.f_1.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_1 = __f0.clone();
r_2 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_1)) };
}
_ => {
__nm_trap();
}
}
}
return r_2;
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

pub fn k_strata_kernel_rules_assigned_roles_a8e09eeb_u(mut a0: Tstd_Map_b4c7e4e8, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_PrincipalId) -> Tstd_Set_a4e5261e {
let mut t_0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut x_1: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_2: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Tstrata_types_TeamDef = Tstrata_types_TeamDef::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_16: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_30473c54_u(t_0, a0, a2.clone());
{ let __nm_s = x_1;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_3 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
t_5 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(a1);
t_6 = x_4;
t_8 = 0u64;
t_9 = (t_5.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.rules.assigned_roles");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_12 = t_7.f_2.clone();
t_13 = k_std_set_has_f7dc0dff_u(t_11, t_12, a2.clone());
if (t_13) != 0 {
t_14 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_15 = t_7.f_3.clone();
r_16 = k_std_set_union_8cc807ba_u(t_14, t_6, t_15);
} else {
r_16 = t_6;
}
t_6 = r_16;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6;
}

pub fn k_strata_kernel_rules_authorize_needing_68404312_u_l_146(mut cp_148: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
t_147 = a0.f_2.clone();
return k_strata_types_ObjectTypeId_eq_ee014195_u(t_147, cp_148);
}

pub fn k_strata_kernel_rules_effective_permission_f4c239b6_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_1aa56dfa {
let mut t_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_2: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_3: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_1 = k_std_set_elements_7ed4fff1(t_0);
t_2 = k_std_set_empty_8023d987();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.rules.effective_permissions");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
t_9 = a0.f_5.clone();
t_10 = k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(t_9, t_4);
t_3 = k_std_set_union_b5836fc7_u(t_8, t_3, t_10);
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_rules_insufficient_f1fa08ec(mut a0: Tstrata_types_StateNeed) -> Tstrata_types_DomainError {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
x_0 = k_strata_kernel_debug_types_StateNeed_daab0f04(a0.clone());
x_1 = __nm_cat(&*(Arc::<str>::from("the snapshot does not cover ")), &*(x_0.clone()));
x_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("coverage"), x_0);
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_4 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_5 = { let mut __t = t_4; let __v = x_2; __nm_push("strata.kernel.rules.insufficient", &mut __t, __v); __t };
t_6 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C1(a0)) };
return Tstrata_types_DomainError { f_0: t_3, f_1: x_1, f_2: t_5, f_3: t_6 };
}

pub fn k_strata_kernel_rules_roles_of_b70b3808_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> Tstd_Set_a4e5261e {
let mut t_0: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_3: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut t_4: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_6: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_11 = k_std_set_empty_1c7e9b02();
}
__nm_Tstrata_types_Principal::C1 => {
t_0 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_11 = k_std_set_singleton_da42c43d(t_0);
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_5.clone();
x_3 = k_strata_kernel_automation_automation_role_d889f745_u(t_2, v_1.clone());
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
t_4 = a0.f_6.clone();
t_5 = a0.f_5.clone();
x_6 = k_strata_kernel_rules_assigned_roles_a8e09eeb_u(t_4, t_5, v_1);
t_7 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_types_public_role_c2db6245(0u8);
r_10 = k_std_set_insert_d807bca6_u(t_7, x_6, t_8);
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
v_9 = __f0.clone();
r_10 = v_9;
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

pub fn k_strata_kernel_schema_ObjectAction_of_55de556e(mut a0: Tstrata_types_Action) -> Tstd_Option_bdfa7315 {
let mut t_0: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_1: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_2: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut t_3: Tstrata_types_ObjectAction = Tstrata_types_ObjectAction::__nm_zero();
let mut r_4: Tstd_Option_bdfa7315 = Tstd_Option_bdfa7315::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Action::C0 => {
t_0 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C0) };
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_0)) };
}
__nm_Tstrata_types_Action::C1 => {
t_1 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C1) };
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_1)) };
}
__nm_Tstrata_types_Action::C2 => {
t_2 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C2) };
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_2)) };
}
__nm_Tstrata_types_Action::C3 => {
t_3 = Tstrata_types_ObjectAction { v: Arc::new(__nm_Tstrata_types_ObjectAction::C3) };
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C1(t_3)) };
}
__nm_Tstrata_types_Action::C4 => {
r_4 = Tstd_Option_bdfa7315 { v: Arc::new(__nm_Tstd_Option_bdfa7315::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_schema_Permission_grants_2675fc16(mut a0: Tstrata_types_Permission) -> Arc<Vec<Tstrata_types_Grant>> {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstd_Set_ce3f58bf = Tstd_Set_ce3f58bf::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_ObjectAction>> = Arc::new(Vec::new());
let mut t_8: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant> = (Arc::new(|_p0: Tstrata_types_ObjectAction| -> Tstrata_types_Grant { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant>);
let mut t_9: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut r_13: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Permission::C0(__f0) => {
v_0 = __f0.clone();
t_1 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_2 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_0)) };
r_13 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.schema.Permission.grants", &mut __t, __v); __t };
}
__nm_Tstrata_types_Permission::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
t_5 = k_std_set_elements_1cbeed7f(v_4);
t_8 = { let __c0 = v_3; (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Tstrata_types_Grant { k_strata_kernel_schema_Permission_grants_2675fc16_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstrata_types_Grant>) };
t_9 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_10 = 0u64;
t_11 = (t_5.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.schema.Permission.grants");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
{ let __v = (&*(t_8.clone()))(t_5[__nm_ix(t_10)].clone()); __nm_push("strata.kernel.schema.Permission.grants", &mut t_9, __v); }
t_10 = (t_10).wrapping_add(1u64);
}
r_13 = t_9;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_schema_Permission_grants_2675fc16_l_6(mut cp_7: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_ObjectAction) -> Tstrata_types_Grant {
return Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C1(cp_7, a0)) };
}

pub fn k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InvitationDef>> {
let mut t_0: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut v_1: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_InvitationDef>> = Arc::new(Vec::new());
t_0 = a0.f_5.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_e14a480e::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_InvitationDef>::new());
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_991a66a1(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_TeamDef>> {
let mut t_0: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut v_1: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
t_0 = a0.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_c530722e::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_TeamDef>::new());
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_std_map_values_372d457e(v_1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_schema_TenantSchema_grants_85ea400e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_RoleId) -> Tstd_Set_1aa56dfa {
let mut t_0: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut v_1: Tstd_Map_31574068 = Tstd_Map_31574068::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_236bd226 = Tstd_Option_236bd226::__nm_zero();
let mut x_4: Tstd_Option_236bd226 = Tstd_Option_236bd226::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut r_6: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_Permission = Tstrata_types_Permission::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Tstrata_types_Grant>> = Arc::new(Vec::new());
let mut t_16: Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>);
t_0 = a0.f_3.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d6ed177d::C0 => {
r_3 = Tstd_Option_236bd226 { v: Arc::new(__nm_Tstd_Option_236bd226::C0) };
}
__nm_Tstd_Option_d6ed177d::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_98514bb9_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstd_Option_236bd226::C0 => {
r_6 = Arc::new(Vec::<Tstrata_types_Permission>::new());
}
__nm_Tstd_Option_236bd226::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
t_8 = Arc::new(Vec::<Tstrata_types_Grant>::new());
t_9 = t_8;
t_11 = 0u64;
t_12 = (x_7.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.schema.TenantSchema.grants_of");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = x_7[__nm_ix(t_11)].clone();
t_14 = k_strata_kernel_schema_Permission_grants_2675fc16(t_10);
t_9 = k_std_array_concat_24c5c3a1_u(t_9, t_14);
t_11 = (t_11).wrapping_add(1u64);
}
x_15 = t_9;
t_16 = { (Arc::new(move |_a0: Tstrata_types_Grant| -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering> { k_strata_types_Grant_cmp_051b4698(_a0) }) as Arc<dyn Fn(Tstrata_types_Grant) -> Arc<dyn Fn(Tstrata_types_Grant) -> Tstd_Ordering>>) };
return k_std_set_of_array_893d8d87_u(t_16, x_15);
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

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_1094(mut a0: Tstrata_types_ArgSource) -> u8 {
let mut v_1095: Arc<str> = Arc::<str>::from("");
let mut v_1096: Arc<str> = Arc::<str>::from("");
let mut v_1097: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1098: Arc<str> = Arc::<str>::from("");
let mut v_1099: Arc<str> = Arc::<str>::from("");
let mut v_1100: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_1101: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_1095 = __f0.clone();
r_1101 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_1096 = __f0.clone();
r_1101 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_1097 = __f0.clone();
r_1101 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_1098 = __f0.clone();
v_1099 = __f1.clone();
r_1101 = 1u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_1100 = __f0.clone();
r_1101 = 0u8;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_1101 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_1101;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_349(mut a0: Tstrata_types_FieldDef) -> u8 {
let mut t_350: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut v_351: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_352: u8 = 0u8;
t_350 = a0.f_7.clone();
{ let __nm_s = t_350;
match &*__nm_s.v {
__nm_Tstd_Option_d492c3dc::C0 => {
r_352 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_351 = __f0.clone();
r_352 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_352;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_731(mut cp_733: Tstrata_types_WorkflowId, mut cp_737: Tstrata_types_ObjectTypeId, mut cp_740: Tstrata_types_FieldId, mut a0: Tstrata_types_WorkflowDef) -> u8 {
let mut t_732: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_734: u8 = 0u8;
let mut t_735: u8 = 0u8;
let mut t_736: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_738: u8 = 0u8;
let mut t_739: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_741: u8 = 0u8;
let mut t_742: u8 = 0u8;
t_732 = a0.f_0.clone();
t_734 = k_strata_types_WorkflowId_eq_48098d37_u(t_732, cp_733);
t_735 = ((t_734) ^ (1u8));
t_736 = a0.f_1.clone();
t_738 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_736, cp_737);
t_739 = a0.f_2.clone();
t_741 = k_strata_types_FieldId_eq_929a38f5_u(t_739, cp_740);
t_742 = ((t_738) & (t_741));
return ((t_735) & (t_742));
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

pub fn k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(mut a0: Tstrata_types_WorkflowDef) -> Tstd_Set_284063f7 {
let mut t_0: Arc<Vec<Tstrata_types_WorkflowTransition>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_3: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_4.clone();
t_1 = a0.f_3.clone();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.schema.WorkflowDef.states");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = t_3.f_1.clone();
t_10 = k_std_set_insert_9d1a40e7_u(t_8, t_2, t_9);
t_11 = t_3.f_2.clone();
t_2 = k_std_set_insert_9d1a40e7_u(t_7, t_10, t_11);
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_schema_mentions_field_f70e150d(mut a0: Tstrata_types_Expr) -> u8 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u8 = 0u8;
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_12: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_14: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut v_23: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: u8 = 0u8;
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut v_54: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut v_63: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: u8 = 0u8;
let mut t_68: u8 = 0u8;
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_70: u8 = 0u8;
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.schema.mentions_field");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_3 = k_std_str_starts_with_27c40306_u(v_2, Arc::<str>::from("$"));
r_70 = ((t_3) ^ (1u8));
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_7 = __f0.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_70 = 0u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_70 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_8 = __f0.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_9 = __f0.clone();
tcp_a0 = v_9;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_schema_mentions_field_f70e150d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_70 = k_std_array_any_69022441_u(t_11, v_10);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_12 = __f0.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_schema_mentions_field_f70e150d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_70 = k_std_array_any_69022441_u(t_13, v_12);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
t_17 = k_strata_kernel_schema_mentions_field_f70e150d(v_15);
t_18 = k_strata_kernel_schema_mentions_field_f70e150d(v_16);
r_70 = ((t_17) | (t_18));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = k_strata_kernel_schema_mentions_field_f70e150d(v_19);
t_22 = k_strata_kernel_schema_mentions_field_f70e150d(v_20);
r_70 = ((t_21) | (t_22));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_23 = __f0.clone();
tcp_a0 = v_23;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_24 = __f0.clone();
tcp_a0 = v_24;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_25 = __f0.clone();
tcp_a0 = v_25;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
t_28 = k_strata_kernel_schema_mentions_field_f70e150d(v_26);
t_29 = k_strata_kernel_schema_mentions_field_f70e150d(v_27);
r_70 = ((t_28) | (t_29));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
t_32 = k_strata_kernel_schema_mentions_field_f70e150d(v_30);
t_33 = k_strata_kernel_schema_mentions_field_f70e150d(v_31);
r_70 = ((t_32) | (t_33));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_34 = __f0.clone();
tcp_a0 = v_34;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_35 = __f0.clone();
tcp_a0 = v_35;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_36 = __f0.clone();
tcp_a0 = v_36;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
t_41 = k_strata_kernel_schema_mentions_field_f70e150d(v_37);
t_42 = k_strata_kernel_schema_mentions_field_f70e150d(v_38);
t_43 = k_strata_kernel_schema_mentions_field_f70e150d(v_39);
t_44 = k_strata_kernel_schema_mentions_field_f70e150d(v_40);
t_45 = ((t_43) | (t_44));
t_46 = ((t_42) | (t_45));
r_70 = ((t_41) | (t_46));
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
t_50 = k_strata_kernel_schema_mentions_field_f70e150d(v_47);
t_51 = k_strata_kernel_schema_mentions_field_f70e150d(v_48);
t_52 = k_strata_kernel_schema_mentions_field_f70e150d(v_49);
t_53 = ((t_51) | (t_52));
r_70 = ((t_50) | (t_53));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
v_56 = __f2.clone();
t_57 = k_strata_kernel_schema_mentions_field_f70e150d(v_55);
t_58 = k_strata_kernel_schema_mentions_field_f70e150d(v_56);
r_70 = ((t_57) | (t_58));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
t_61 = k_strata_kernel_schema_mentions_field_f70e150d(v_59);
t_62 = k_strata_kernel_schema_mentions_field_f70e150d(v_60);
r_70 = ((t_61) | (t_62));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
tcp_a0 = v_64;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
t_67 = k_strata_kernel_schema_mentions_field_f70e150d(v_65);
t_68 = k_strata_kernel_schema_mentions_field_f70e150d(v_66);
r_70 = ((t_67) | (t_68));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_69 = __f0.clone();
tcp_a0 = v_69;
a0 = tcp_a0;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_70;
}
}

pub fn k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(mut a0: u8) -> Big {
return Big::S(10000i64);
}

pub fn k_strata_kernel_scoped_of_8d431571_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_types_ScopedRole>> {
let mut t_0: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8> = (Arc::new(|_p0: Tstrata_types_ScopedRole| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>);
let mut r_6: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
t_0 = a0.f_21.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_6 = Arc::new(Vec::<Tstrata_types_ScopedRole>::new());
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_1 = __f0.clone();
t_5 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_ScopedRole| -> u8 { k_strata_kernel_scoped_of_8d431571_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ScopedRole) -> u8>) };
r_6 = k_std_array_filter_718768e5_u(t_5, v_1);
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_scoped_of_8d431571_u_l_2(mut cp_4: Tstrata_types_PrincipalId, mut a0: Tstrata_types_ScopedRole) -> u8 {
let mut t_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_3 = a0.f_0.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_3, cp_4);
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Expr) -> Tstd_Option_01f6520e {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut v_7: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_8: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_14: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_15: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_16: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut x_17: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_18: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_19: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_25: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_37: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_38: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_39: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_4 = a1.f_0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("no object type ")), &*(t_4));
t_6 = Tstd_Tuple2_72ac6b2c { f_0: t_3, f_1: t_5 };
r_39 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_6)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_2.clone();
t_9 = k_std_set_empty_f00da84b();
t_10 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_11 = a0.f_2.clone();
t_12 = k_std_map_keys_ba6a3fde(t_11);
t_13 = k_std_set_of_array_d69bd383_u(t_10, t_12);
t_14 = a0.f_1.clone();
x_15 = Tstrata_kernel_expr_TypeEnv { f_0: t_8, f_1: t_9, f_2: t_13, f_3: t_14 };
t_16 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_15);
x_17 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a2, t_16);
{ let __nm_s = x_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_18 = __f0.clone();
t_19 = Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
t_20 = k_strata_types_Shape_eq_003b5d33_u(v_18.clone(), t_19);
if (t_20) != 0 {
r_25 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
} else {
t_21 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_22 = k_strata_kernel_debug_types_Shape_d236c0b5(v_18);
t_23 = __nm_cat(&*(Arc::<str>::from("a scope predicate is a truth value, not ")), &*(t_22));
t_24 = Tstd_Tuple2_72ac6b2c { f_0: t_21, f_1: t_23 };
r_25 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_24)) };
}
r_38 = r_25;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_26 = __f0.clone();
t_27 = k_std_str_contains_d3ca5232_u(v_26.clone(), Arc::<str>::from("unknown field"));
if (t_27) != 0 {
t_28 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C28) };
t_29 = a1.f_0.clone();
t_30 = __nm_cat(&*(Arc::<str>::from("the scope names a field ")), &*(t_29));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from(" does not declare: ")));
t_32 = __nm_cat(&*(t_31), &*(v_26));
t_33 = Tstd_Tuple2_72ac6b2c { f_0: t_28, f_1: t_32 };
r_37 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_33)) };
} else {
t_34 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_35 = __nm_cat(&*(Arc::<str>::from("the scope: ")), &*(v_26));
t_36 = Tstd_Tuple2_72ac6b2c { f_0: t_34, f_1: t_35 };
r_37 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_36)) };
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
_ => {
__nm_trap();
}
}
}
return r_39;
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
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
let mut t_13: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut t_14: Tstd_Tuple2_ab385f68 = Tstd_Tuple2_ab385f68::__nm_zero();
let mut t_15: Tstd_Tuple2_ab385f68 = Tstd_Tuple2_ab385f68::__nm_zero();
let mut t_16: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut x_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_32: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_33: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut r_38: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_41: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_44: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_52: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_53: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut r_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_58: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_59: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_60: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>>);
let mut t_61: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_62: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>);
let mut t_63: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_64: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple3_5490c036| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>);
let mut t_65: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut t_66: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_67: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: Tstd_Tuple3_5490c036 = Tstd_Tuple3_5490c036::__nm_zero();
let mut t_70: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_71: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>>);
let mut t_72: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_73: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>);
let mut t_74: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_75: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple3_5490c036| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>);
let mut t_76: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut t_77: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_78: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_80: Tstd_Tuple3_5490c036 = Tstd_Tuple3_5490c036::__nm_zero();
let mut t_81: Big = Big::default();
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut x_86: Tstd_Tuple2_ab385f68 = Tstd_Tuple2_ab385f68::__nm_zero();
let mut x_87: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut x_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
let mut t_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_91: Tstd_Tuple2_beea50e4 = Tstd_Tuple2_beea50e4::__nm_zero();
let mut t_92: u64 = 0u64;
let mut t_93: u64 = 0u64;
let mut t_95: Tstd_Tuple3_5490c036 = Tstd_Tuple3_5490c036::__nm_zero();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut t_99: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Big = Big::default();
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_21.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_116 = a1;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_1 = __f0.clone();
x_2 = __nm_bofu((((v_1.len() as u64)) as u128));
t_3 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_4 = __nm_blt(t_3, x_2.clone());
if (t_4) != 0 {
t_5 = __nm_bdec(x_2);
t_6 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(" scoped role assignments is more than the maximum of ")));
t_8 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(&*(t_7), &*(t_9));
r_11 = { let mut __t = a1; let __v = t_10; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_11 = a1;
}
x_12 = r_11;
t_13 = k_std_map_empty_6e9bd860();
t_14 = Tstd_Tuple2_ab385f68 { f_0: x_12, f_1: t_13 };
t_15 = t_14;
t_17 = 0u64;
t_18 = (v_1.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.scoped.problems");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = v_1[__nm_ix(t_17)].clone();
t_20 = t_16.f_1.clone();
t_21 = t_20.f_0.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("scoped role ")), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" of ")));
t_24 = t_16.f_0.clone();
t_25 = t_24.f_0.clone();
t_26 = __nm_cat(&*(t_23), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" on ")));
t_28 = t_16.f_2.clone();
t_29 = t_28.f_0.clone();
x_30 = __nm_cat(&*(t_27), &*(t_29));
t_31 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_32 = a0.f_2.clone();
t_33 = t_16.f_1.clone();
t_34 = k_std_map_has_17017063_u(t_31, t_32, t_33);
t_35 = ((t_34) ^ (1u8));
if (t_35) != 0 {
t_36 = t_15.f_0.clone();
t_37 = __nm_cat(&*(x_30.clone()), &*(Arc::<str>::from(": unknown role")));
r_38 = { let mut __t = t_36; let __v = t_37; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_38 = t_15.f_0.clone();
}
x_39 = r_38;
t_40 = t_16.f_1.clone();
t_41 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_42 = k_strata_types_RoleId_eq_72a603d0_u(t_40, t_41);
t_43 = t_16.f_1.clone();
t_44 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_45 = k_strata_types_RoleId_eq_72a603d0_u(t_43, t_44);
t_46 = ((t_42) | (t_45));
if (t_46) != 0 {
t_47 = __nm_cat(&*(x_30.clone()), &*(Arc::<str>::from(": the role is not narrowed by a scope")));
r_48 = { let mut __t = x_39; let __v = t_47; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_48 = x_39;
}
x_49 = r_48;
t_50 = t_16.f_2.clone();
t_51 = t_16.f_3.clone();
t_52 = k_strata_kernel_scoped_predicate_problem_cb79191d_u(a0.clone(), t_50, t_51);
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_01f6520e::C0 => {
r_57 = x_49;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_53 = __f0.clone();
t_54 = __nm_cat(&*(x_30), &*(Arc::<str>::from(": ")));
t_55 = v_53.f_1.clone();
t_56 = __nm_cat(&*(t_54), &*(t_55));
r_57 = { let mut __t = x_49; let __v = t_56; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
t_59 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_60 = k_std_Tuple3_cmp_10996f90(t_59);
t_61 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_62 = (&*(t_60))(t_61);
t_63 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_64 = (&*(t_62))(t_63);
t_65 = t_15.f_1.clone();
t_66 = t_16.f_0.clone();
t_67 = t_16.f_1.clone();
t_68 = t_16.f_2.clone();
t_69 = Tstd_Tuple3_5490c036 { f_0: t_66, f_1: t_67, f_2: t_68 };
t_70 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_71 = k_std_Tuple3_cmp_10996f90(t_70);
t_72 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_73 = (&*(t_71))(t_72);
t_74 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_75 = (&*(t_73))(t_74);
t_76 = t_15.f_1.clone();
t_77 = t_16.f_0.clone();
t_78 = t_16.f_1.clone();
t_79 = t_16.f_2.clone();
t_80 = Tstd_Tuple3_5490c036 { f_0: t_77, f_1: t_78, f_2: t_79 };
t_81 = Big::S(0i64);
t_82 = k_std_map_get_or_5107f015_u(t_75, t_76, t_80, t_81);
t_83 = Big::S(1i64);
t_84 = __nm_badd(t_82, t_83);
t_85 = k_std_map_insert_4e160822_u(t_64, t_65, t_69, t_84);
t_15 = Tstd_Tuple2_ab385f68 { f_0: x_58, f_1: t_85 };
t_17 = (t_17).wrapping_add(1u64);
}
x_86 = t_15;
x_87 = x_86.f_1.clone();
x_88 = x_86.f_0.clone();
t_89 = k_std_map_entries_7e78d808(x_87);
t_90 = x_88;
t_92 = 0u64;
t_93 = (t_89.len() as u64);
'l_L_94: loop {
__nm_tick("strata.kernel.scoped.problems");
if ((((t_92) >= (t_93)) as u8)) != 0 {
break 'l_L_94;
} else {
}
t_91 = t_89[__nm_ix(t_92)].clone();
t_95 = t_91.f_0.clone();
t_96 = Big::S(1i64);
t_97 = t_91.f_1.clone();
t_98 = __nm_blt(t_96, t_97);
if (t_98) != 0 {
t_99 = t_95.f_1.clone();
t_100 = t_99.f_0.clone();
t_101 = __nm_cat(&*(Arc::<str>::from("scoped role ")), &*(t_100));
t_102 = __nm_cat(&*(t_101), &*(Arc::<str>::from(" of ")));
t_103 = t_95.f_0.clone();
t_104 = t_103.f_0.clone();
t_105 = __nm_cat(&*(t_102), &*(t_104));
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from(" on ")));
t_107 = t_95.f_2.clone();
t_108 = t_107.f_0.clone();
t_109 = __nm_cat(&*(t_106), &*(t_108));
t_110 = __nm_cat(&*(t_109), &*(Arc::<str>::from(" is assigned ")));
t_111 = t_91.f_1.clone();
t_112 = __nm_bdec(t_111);
t_113 = __nm_cat(&*(t_110), &*(t_112));
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" times")));
r_115 = { let mut __t = t_90; let __v = t_114; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_115 = t_90;
}
t_90 = r_115;
t_92 = (t_92).wrapping_add(1u64);
}
r_116 = t_90;
}
_ => {
__nm_trap();
}
}
}
return r_116;
}

pub fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("member_names");
}

pub fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a(0u8);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.settings.PLATFORM_SETTINGS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u(mut a0: Arc<str>, mut a1: Tstrata_types_SettingDef, mut a2: Tstrata_types_SettingAllowed, mut a3: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut v_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_20: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut r_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_40: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut r_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_47: i64 = 0i64;
let mut v_48: i64 = 0i64;
let mut t_49: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_50: u8 = 0u8;
let mut v_51: i64 = 0i64;
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut v_55: i64 = 0i64;
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut v_58: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_60: u8 = 0u8;
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: u8 = 0u8;
let mut t_66: u8 = 0u8;
let mut t_67: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: u8 = 0u8;
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut r_77: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_78: Big = Big::default();
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Big = Big::default();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: u8 = 0u8;
let mut t_90: u8 = 0u8;
let mut t_91: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: u8 = 0u8;
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut r_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_102: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_103: Big = Big::default();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Big = Big::default();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: u8 = 0u8;
let mut t_113: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut t_117: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: u8 = 0u8;
let mut t_120: u8 = 0u8;
let mut t_121: u8 = 0u8;
let mut t_122: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut r_127: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_128: Big = Big::default();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Big = Big::default();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: u8 = 0u8;
let mut t_140: u8 = 0u8;
let mut t_141: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: u8 = 0u8;
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut r_151: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_153: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_154: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_155: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: u8 = 0u8;
let mut t_158: u8 = 0u8;
let mut t_159: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut r_164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_165: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
v_0 = __f0.clone();
t_4 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_settings_allowed_definitio_e1578d48_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_5 = k_std_array_any_8ead2542_u(t_4, v_0.clone());
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
t_7 = __nm_bofu((((v_0.len() as u64)) as u128));
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_7, t_8);
if (t_9) != 0 {
t_10 = __nm_cat(&*(a0.clone()), &*(Arc::<str>::from(": a closed list allows at least one value")));
r_11 = { let mut __t = a3; let __v = t_10; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_11 = a3;
}
t_12 = r_11;
t_14 = 0u64;
t_15 = (v_0.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.settings.allowed_definition_problems");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = v_0[__nm_ix(t_14)].clone();
t_17 = a1.f_2.clone();
t_18 = t_17.f_0.clone();
t_19 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_18, t_13);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_01f6520e::C0 => {
r_25 = t_12;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_20 = __f0.clone();
t_21 = v_20.f_1.clone();
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" (WG-5600)")));
t_23 = __nm_cat(&*(Arc::<str>::from(": allowed value: ")), &*(t_22));
t_24 = __nm_cat(&*(a0.clone()), &*(t_23));
r_25 = { let mut __t = t_12; let __v = t_24; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_25;
t_14 = (t_14).wrapping_add(1u64);
}
t_26 = __nm_cat(&*(a0), &*(Arc::<str>::from(": the default is not one of the allowed values (WG-5600)")));
r_46 = { let mut __t = t_12; let __v = t_26; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_27 = __nm_bofu((((v_0.len() as u64)) as u128));
t_28 = Big::S(0i64);
t_29 = __nm_beq(t_27, t_28);
if (t_29) != 0 {
t_30 = __nm_cat(&*(a0.clone()), &*(Arc::<str>::from(": a closed list allows at least one value")));
r_31 = { let mut __t = a3; let __v = t_30; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_31 = a3;
}
t_32 = r_31;
t_34 = 0u64;
t_35 = (v_0.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.settings.allowed_definition_problems");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = v_0[__nm_ix(t_34)].clone();
t_37 = a1.f_2.clone();
t_38 = t_37.f_0.clone();
t_39 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_38, t_33);
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Option_01f6520e::C0 => {
r_45 = t_32;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_40 = __f0.clone();
t_41 = v_40.f_1.clone();
t_42 = __nm_cat(&*(t_41), &*(Arc::<str>::from(" (WG-5600)")));
t_43 = __nm_cat(&*(Arc::<str>::from(": allowed value: ")), &*(t_42));
t_44 = __nm_cat(&*(a0.clone()), &*(t_43));
r_45 = { let mut __t = t_32; let __v = t_44; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_45;
t_34 = (t_34).wrapping_add(1u64);
}
r_46 = t_32;
}
r_165 = r_46;
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
t_49 = a1.f_3.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_60 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_50 = __f0.clone();
r_60 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_51 = __f0.clone();
t_52 = (((v_47) <= (v_51)) as u8);
t_53 = (((v_51) <= (v_48)) as u8);
r_60 = ((t_52) & (t_53));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_54 = __f0.clone();
r_60 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_55 = __f0.clone();
t_56 = (((v_47) <= (v_55)) as u8);
t_57 = (((v_55) <= (v_48)) as u8);
r_60 = ((t_56) & (t_57));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_58 = __f0.clone();
r_60 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_59 = __f0.clone();
r_60 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_61 = ((r_60) ^ (1u8));
if (t_61) != 0 {
t_62 = (((v_48) < (v_47)) as u8);
if (t_62) != 0 {
t_63 = a1.f_2.clone();
t_64 = t_63.f_0.clone();
t_65 = __nm_seq(&*(t_64), &*(Arc::<str>::from("i64")));
t_66 = ((t_65) ^ (1u8));
t_67 = a1.f_2.clone();
t_68 = t_67.f_0.clone();
t_69 = __nm_seq(&*(t_68), &*(Arc::<str>::from("timestamp")));
t_70 = ((t_69) ^ (1u8));
t_71 = ((t_66) & (t_70));
if (t_71) != 0 {
t_72 = a1.f_2.clone();
t_73 = t_72.f_0.clone();
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(" (WG-5600)")));
t_75 = __nm_cat(&*(Arc::<str>::from(": a range allows whole numbers, not type ")), &*(t_74));
t_76 = __nm_cat(&*(a0.clone()), &*(t_75));
r_77 = { let mut __t = a3; let __v = t_76; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_77 = a3;
}
t_78 = __nm_bofs(((v_47) as i128));
t_79 = __nm_bdec(t_78);
t_80 = __nm_bofs(((v_48) as i128));
t_81 = __nm_bdec(t_80);
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(" (WG-5600)")));
t_83 = __nm_cat(&*(Arc::<str>::from(" is more than ")), &*(t_82));
t_84 = __nm_cat(&*(t_79), &*(t_83));
t_85 = __nm_cat(&*(Arc::<str>::from(": the range is empty: ")), &*(t_84));
t_86 = __nm_cat(&*(a0.clone()), &*(t_85));
r_102 = { let mut __t = r_77; let __v = t_86; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_87 = a1.f_2.clone();
t_88 = t_87.f_0.clone();
t_89 = __nm_seq(&*(t_88), &*(Arc::<str>::from("i64")));
t_90 = ((t_89) ^ (1u8));
t_91 = a1.f_2.clone();
t_92 = t_91.f_0.clone();
t_93 = __nm_seq(&*(t_92), &*(Arc::<str>::from("timestamp")));
t_94 = ((t_93) ^ (1u8));
t_95 = ((t_90) & (t_94));
if (t_95) != 0 {
t_96 = a1.f_2.clone();
t_97 = t_96.f_0.clone();
t_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(" (WG-5600)")));
t_99 = __nm_cat(&*(Arc::<str>::from(": a range allows whole numbers, not type ")), &*(t_98));
t_100 = __nm_cat(&*(a0.clone()), &*(t_99));
r_101 = { let mut __t = a3; let __v = t_100; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_101 = a3;
}
r_102 = r_101;
}
t_103 = __nm_bofs(((v_47) as i128));
t_104 = __nm_bdec(t_103);
t_105 = __nm_bofs(((v_48) as i128));
t_106 = __nm_bdec(t_105);
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" (WG-5600)")));
t_108 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_107));
t_109 = __nm_cat(&*(t_104), &*(t_108));
t_110 = __nm_cat(&*(Arc::<str>::from(": the default is outside the range ")), &*(t_109));
t_111 = __nm_cat(&*(a0), &*(t_110));
r_153 = { let mut __t = r_102; let __v = t_111; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_112 = (((v_48) < (v_47)) as u8);
if (t_112) != 0 {
t_113 = a1.f_2.clone();
t_114 = t_113.f_0.clone();
t_115 = __nm_seq(&*(t_114), &*(Arc::<str>::from("i64")));
t_116 = ((t_115) ^ (1u8));
t_117 = a1.f_2.clone();
t_118 = t_117.f_0.clone();
t_119 = __nm_seq(&*(t_118), &*(Arc::<str>::from("timestamp")));
t_120 = ((t_119) ^ (1u8));
t_121 = ((t_116) & (t_120));
if (t_121) != 0 {
t_122 = a1.f_2.clone();
t_123 = t_122.f_0.clone();
t_124 = __nm_cat(&*(t_123), &*(Arc::<str>::from(" (WG-5600)")));
t_125 = __nm_cat(&*(Arc::<str>::from(": a range allows whole numbers, not type ")), &*(t_124));
t_126 = __nm_cat(&*(a0.clone()), &*(t_125));
r_127 = { let mut __t = a3; let __v = t_126; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_127 = a3;
}
t_128 = __nm_bofs(((v_47) as i128));
t_129 = __nm_bdec(t_128);
t_130 = __nm_bofs(((v_48) as i128));
t_131 = __nm_bdec(t_130);
t_132 = __nm_cat(&*(t_131), &*(Arc::<str>::from(" (WG-5600)")));
t_133 = __nm_cat(&*(Arc::<str>::from(" is more than ")), &*(t_132));
t_134 = __nm_cat(&*(t_129), &*(t_133));
t_135 = __nm_cat(&*(Arc::<str>::from(": the range is empty: ")), &*(t_134));
t_136 = __nm_cat(&*(a0), &*(t_135));
r_152 = { let mut __t = r_127; let __v = t_136; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_137 = a1.f_2.clone();
t_138 = t_137.f_0.clone();
t_139 = __nm_seq(&*(t_138), &*(Arc::<str>::from("i64")));
t_140 = ((t_139) ^ (1u8));
t_141 = a1.f_2.clone();
t_142 = t_141.f_0.clone();
t_143 = __nm_seq(&*(t_142), &*(Arc::<str>::from("timestamp")));
t_144 = ((t_143) ^ (1u8));
t_145 = ((t_140) & (t_144));
if (t_145) != 0 {
t_146 = a1.f_2.clone();
t_147 = t_146.f_0.clone();
t_148 = __nm_cat(&*(t_147), &*(Arc::<str>::from(" (WG-5600)")));
t_149 = __nm_cat(&*(Arc::<str>::from(": a range allows whole numbers, not type ")), &*(t_148));
t_150 = __nm_cat(&*(a0), &*(t_149));
r_151 = { let mut __t = a3; let __v = t_150; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_151 = a3;
}
r_152 = r_151;
}
r_153 = r_152;
}
r_165 = r_153;
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
v_154 = __f0.clone();
t_155 = a1.f_2.clone();
t_156 = t_155.f_0.clone();
t_157 = __nm_seq(&*(t_156), &*(Arc::<str>::from("i64")));
t_158 = ((t_157) ^ (1u8));
if (t_158) != 0 {
t_159 = a1.f_2.clone();
t_160 = t_159.f_0.clone();
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(" (WG-5600)")));
t_162 = __nm_cat(&*(Arc::<str>::from(": a reference names a record by a whole number, so its type is i64, not ")), &*(t_161));
t_163 = __nm_cat(&*(a0), &*(t_162));
r_164 = { let mut __t = a3; let __v = t_163; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_164 = a3;
}
r_165 = r_164;
}
_ => {
__nm_trap();
}
}
}
return r_165;
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_l_1(mut cp_2: Tstrata_types_SettingDef, mut a0: Tstrata_types_Value) -> u8 {
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_3 = cp_2.f_3.clone();
return k_strata_types_Value_eq_f48447d0_u(a0, t_3);
}

pub fn k_strata_kernel_settings_definition_4873b07d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_81423e43 {
let mut x_0: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut x_4: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_7: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_8: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_15: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_16: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_17: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_18: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
x_0 = a0.f_13.clone();
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_3 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_074f7c47_u(t_2, v_1, a1.clone());
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_5 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
t_6 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.settings.definition");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
t_12 = t_8.f_0.clone();
t_13 = k_strata_types_SettingId_eq_2c123bba_u(t_12, a1.clone());
if (t_13) != 0 {
r_14 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(t_8)) };
} else {
r_14 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
}
r_16 = r_14;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_15 = __f0.clone();
r_16 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_16;
t_9 = (t_9).wrapping_add(1u64);
}
r_18 = t_7;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_17 = __f0.clone();
r_18 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(v_17)) };
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>, mut a2: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut v_1: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Big = Big::default();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut x_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_24: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_25: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut r_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_35: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: u8 = 0u8;
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut r_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_43: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut v_44: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut r_45: u8 = 0u8;
let mut r_46: u8 = 0u8;
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut r_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_50: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: u8 = 0u8;
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_62: u8 = 0u8;
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut r_64: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_65: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_66: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_67: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_70: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_71: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_72: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut r_77: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_80: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut v_81: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_82: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_83: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_84: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_85: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_13.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_d569fa66::C0 => {
r_85 = a2;
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0.clone();
x_2 = k_std_map_size_335da5fe(v_1.clone());
t_3 = k_strata_kernel_limits_MAX_SETTINGS_2869536e(0u8);
t_4 = __nm_blt(t_3, x_2.clone());
if (t_4) != 0 {
t_5 = __nm_bdec(x_2);
t_6 = k_strata_kernel_limits_MAX_SETTINGS_2869536e(0u8);
t_7 = __nm_bdec(t_6);
t_8 = __nm_cat(&*(Arc::<str>::from(" settings is more than the maximum of ")), &*(t_7));
t_9 = __nm_cat(&*(t_5), &*(t_8));
t_10 = __nm_cat(&*(Arc::<str>::from("limit: ")), &*(t_9));
r_11 = { let mut __t = a2; let __v = t_10; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_11 = a2;
}
x_12 = r_11;
t_13 = k_std_map_entries_f6179a58(v_1);
t_14 = x_12;
t_16 = 0u64;
t_17 = (t_13.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.settings.definition_problems_against");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_13[__nm_ix(t_16)].clone();
t_19 = t_15.f_1.clone();
t_20 = t_19.f_0.clone();
t_21 = t_20.f_0.clone();
x_22 = __nm_cat(&*(Arc::<str>::from("setting ")), &*(t_21));
t_23 = t_15.f_0.clone();
t_24 = t_15.f_1.clone();
t_25 = t_24.f_0.clone();
t_26 = k_strata_types_SettingId_eq_2c123bba_u(t_23, t_25);
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
t_28 = t_15.f_0.clone();
t_29 = t_28.f_0.clone();
t_30 = __nm_cat(&*(Arc::<str>::from(": held under the key ")), &*(t_29));
t_31 = __nm_cat(&*(x_22.clone()), &*(t_30));
r_32 = { let mut __t = t_14; let __v = t_31; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_32 = t_14;
}
x_33 = r_32;
t_34 = t_15.f_1.clone();
t_35 = t_34.f_4.clone();
t_36 = k_std_set_size_77bcfc52(t_35);
t_37 = Big::S(0i64);
t_38 = __nm_beq(t_36, t_37);
if (t_38) != 0 {
t_39 = __nm_cat(&*(x_22.clone()), &*(Arc::<str>::from(": a setting allows at least one level")));
r_40 = { let mut __t = x_33; let __v = t_39; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_40 = x_33;
}
x_41 = r_40;
t_42 = t_15.f_1.clone();
t_43 = t_42.f_5.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_0a901e80::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_44 = __f0.clone();
{ let __nm_s = v_44;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_45 = 0u8;
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_45 = 0u8;
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_45 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_45 = 1u8;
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
if (r_46) != 0 {
t_47 = __nm_cat(&*(x_22.clone()), &*(Arc::<str>::from(": a lock is by the platform or the tenant")));
r_48 = { let mut __t = x_41; let __v = t_47; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_48 = x_41;
}
x_49 = r_48;
t_50 = t_15.f_1.clone();
t_51 = t_50.f_1.clone();
t_52 = k_std_str_trim_f3b21b62(t_51);
t_53 = __nm_seq(&*(t_52), &*(Arc::<str>::from("")));
if (t_53) != 0 {
t_54 = __nm_cat(&*(x_22.clone()), &*(Arc::<str>::from(": a setting needs a label")));
r_55 = { let mut __t = x_49; let __v = t_54; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_55 = x_49;
}
x_56 = r_55;
t_61 = { let __c0 = t_15.f_1.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_settings_definition_proble_17431caa_u_l_57(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_62 = k_std_array_any_2cbde623_u(t_61, a1.clone());
if (t_62) != 0 {
t_63 = __nm_cat(&*(x_22.clone()), &*(Arc::<str>::from(": the name is that of a platform setting (SET-003)")));
r_64 = { let mut __t = x_56; let __v = t_63; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_64 = x_56;
}
x_65 = r_64;
t_66 = t_15.f_1.clone();
t_67 = t_66.f_2.clone();
t_68 = t_67.f_0.clone();
t_69 = t_15.f_1.clone();
t_70 = t_69.f_3.clone();
t_71 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_68, t_70);
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_01f6520e::C0 => {
r_77 = x_65;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_72 = __f0.clone();
t_73 = v_72.f_1.clone();
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(" (SET-002)")));
t_75 = __nm_cat(&*(Arc::<str>::from(": default: ")), &*(t_74));
t_76 = __nm_cat(&*(x_22.clone()), &*(t_75));
r_77 = { let mut __t = x_65; let __v = t_76; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_78 = r_77;
t_79 = t_15.f_1.clone();
t_80 = t_79.f_8.clone();
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_94b86190::C0 => {
r_83 = x_78;
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_81 = __f0.clone();
t_82 = t_15.f_1.clone();
r_83 = k_strata_kernel_settings_allowed_definitio_e1578d48_u(x_22, t_82, v_81, x_78);
}
_ => {
__nm_trap();
}
}
}
x_84 = r_83;
t_14 = x_84;
t_16 = (t_16).wrapping_add(1u64);
}
r_85 = t_14;
}
_ => {
__nm_trap();
}
}
}
return r_85;
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_l_57(mut cp_58: Tstrata_types_SettingDef, mut a0: Arc<str>) -> u8 {
let mut t_59: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
t_59 = cp_58.f_0.clone();
t_60 = t_59.f_0.clone();
return __nm_seq(&*(a0), &*(t_60));
}

pub fn k_strata_kernel_settings_definition_proble_3256fd2f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(0u8);
return k_strata_kernel_settings_definition_proble_17431caa_u(a0, t_0, a1);
}

pub fn k_strata_kernel_settings_is_open_4b796051_u(mut a0: Tstrata_types_SettingDef, mut a1: Tstrata_types_SettingLevel) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut v_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_1 = a0.f_4.clone();
t_2 = k_std_set_has_bc5e3875_u(t_0, t_1, a1.clone());
if (t_2) != 0 {
t_3 = a0.f_5.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_0a901e80::C0 => {
r_7 = 1u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_4 = __f0.clone();
t_5 = k_strata_kernel_settings_rank_94d462f4(a1);
t_6 = k_strata_kernel_settings_rank_94d462f4(v_4);
r_7 = (((t_5) <= (t_6)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
} else {
r_8 = 0u8;
}
return r_8;
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131(mut a0: u8) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_2: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_5: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_6: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_7: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_14: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut t_17: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_18: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_SettingDef>::new());
t_1 = Tstrata_types_SettingId { f_0: Arc::<str>::from("member_names") };
t_2 = Tstrata_types_SettingType { f_0: Arc::<str>::from("string") };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("members"))) };
t_4 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_5 = k_std_set_singleton_787f1cf2(t_4);
t_6 = Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) };
t_7 = Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
t_8 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("Who may see the display names of the members a view names: members (signed-in readers, the default), everyone (anonymous readers too) or nobody. A reader always sees their own name."))) };
t_9 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("members"))) };
t_11 = { let mut __t = t_9; let __v = t_10; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("everyone"))) };
t_13 = { let mut __t = t_11; let __v = t_12; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_14 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::<str>::from("nobody"))) };
t_15 = { let mut __t = t_13; let __v = t_14; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_16 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C0(t_15)) };
t_17 = Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_16)) };
t_18 = Tstrata_types_SettingDef { f_0: t_1, f_1: Arc::<str>::from("Who sees member names"), f_2: t_2, f_3: t_3, f_4: t_5, f_5: t_6, f_6: t_7, f_7: t_8, f_8: t_17 };
return { let mut __t = t_0; let __v = t_18; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
}

pub fn k_strata_kernel_settings_rank_94d462f4(mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut r_0: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
r_0 = 0u8;
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_0 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_0 = 2u8;
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_0 = 3u8;
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u(mut a0: Arc<str>, mut a1: Tstrata_types_Value) -> Tstd_Option_01f6520e {
let mut t_0: u8 = 0u8;
let mut v_1: u8 = 0u8;
let mut v_2: i64 = 0i64;
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: i64 = 0i64;
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_7: u8 = 0u8;
let mut t_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_12: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_19: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_20: u8 = 0u8;
let mut v_21: u8 = 0u8;
let mut v_22: i64 = 0i64;
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut v_24: i64 = 0i64;
let mut v_25: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut t_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_31: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_32: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_39: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_40: u8 = 0u8;
let mut v_41: u8 = 0u8;
let mut v_42: i64 = 0i64;
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut v_44: i64 = 0i64;
let mut v_45: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_46: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_47: u8 = 0u8;
let mut t_48: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_51: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_52: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_53: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_59: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_60: u8 = 0u8;
let mut v_61: u8 = 0u8;
let mut v_62: i64 = 0i64;
let mut v_63: Arc<str> = Arc::<str>::from("");
let mut v_64: i64 = 0i64;
let mut v_65: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_66: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_67: u8 = 0u8;
let mut t_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_71: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_72: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_73: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_79: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_80: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut t_81: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut v_84: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_85: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_89: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_90: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_93: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_94: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_95: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_96: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_97: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_98: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_99: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("bool")));
if (t_0) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1 = __f0.clone();
r_7 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_3 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_4 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_5 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_6 = __f0.clone();
r_7 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_7) != 0 {
t_8 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_11 = Tstd_Tuple2_72ac6b2c { f_0: t_10, f_1: v_9 };
r_12 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_12;
} else {
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_14 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_15 = __nm_cat(&*(Arc::<str>::from(" is not a value of type ")), &*(a0));
t_16 = __nm_cat(&*(t_14), &*(t_15));
t_17 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_16));
t_18 = Tstd_Tuple2_72ac6b2c { f_0: t_13, f_1: t_17 };
r_19 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_18)) };
}
r_99 = r_19;
} else {
t_20 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("i64")));
if (t_20) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_21 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_22 = __f0.clone();
r_27 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_23 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_24 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_25 = __f0.clone();
r_27 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_26 = __f0.clone();
r_27 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_27) != 0 {
t_28 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_32 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_29 = __f0.clone();
t_30 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_31 = Tstd_Tuple2_72ac6b2c { f_0: t_30, f_1: v_29 };
r_32 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_31)) };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_32;
} else {
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_34 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_35 = __nm_cat(&*(Arc::<str>::from(" is not a value of type ")), &*(a0));
t_36 = __nm_cat(&*(t_34), &*(t_35));
t_37 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_36));
t_38 = Tstd_Tuple2_72ac6b2c { f_0: t_33, f_1: t_37 };
r_39 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_38)) };
}
r_98 = r_39;
} else {
t_40 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("string")));
if (t_40) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_41 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_42 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_43 = __f0.clone();
r_47 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_44 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_45 = __f0.clone();
r_47 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_46 = __f0.clone();
r_47 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_47) != 0 {
t_48 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_52 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_49 = __f0.clone();
t_50 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_51 = Tstd_Tuple2_72ac6b2c { f_0: t_50, f_1: v_49 };
r_52 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_52;
} else {
t_53 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_54 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_55 = __nm_cat(&*(Arc::<str>::from(" is not a value of type ")), &*(a0));
t_56 = __nm_cat(&*(t_54), &*(t_55));
t_57 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_56));
t_58 = Tstd_Tuple2_72ac6b2c { f_0: t_53, f_1: t_57 };
r_59 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_58)) };
}
r_97 = r_59;
} else {
t_60 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("timestamp")));
if (t_60) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_61 = __f0.clone();
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_62 = __f0.clone();
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_63 = __f0.clone();
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_64 = __f0.clone();
r_67 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_65 = __f0.clone();
r_67 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_66 = __f0.clone();
r_67 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_67) != 0 {
t_68 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_72 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_69 = __f0.clone();
t_70 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_71 = Tstd_Tuple2_72ac6b2c { f_0: t_70, f_1: v_69 };
r_72 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_71)) };
}
_ => {
__nm_trap();
}
}
}
r_79 = r_72;
} else {
t_73 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_74 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_75 = __nm_cat(&*(Arc::<str>::from(" is not a value of type ")), &*(a0));
t_76 = __nm_cat(&*(t_74), &*(t_75));
t_77 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_76));
t_78 = Tstd_Tuple2_72ac6b2c { f_0: t_73, f_1: t_77 };
r_79 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_78)) };
}
r_96 = r_79;
} else {
t_80 = k_strata_kernel_declared_types_lookup_5619b262(a0.clone());
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_19fb4d02::C0 => {
t_81 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_82 = k_strata_kernel_settings_unknown_type_34f4eaeb(a0);
t_83 = Tstd_Tuple2_72ac6b2c { f_0: t_81, f_1: t_82 };
r_95 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_83)) };
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
v_84 = __f0.clone();
t_85 = k_strata_kernel_declared_types_value_probl_ddbc156d_u(v_84, a1.clone());
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_86 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_86;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_90 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_87 = __f0.clone();
t_88 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_89 = Tstd_Tuple2_72ac6b2c { f_0: t_88, f_1: v_87 };
r_90 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_89)) };
}
_ => {
__nm_trap();
}
}
}
r_94 = r_90;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_91 = __f0.clone();
t_92 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
t_93 = Tstd_Tuple2_72ac6b2c { f_0: t_92, f_1: v_91 };
r_94 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_93)) };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_94;
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
r_97 = r_96;
}
r_98 = r_97;
}
r_99 = r_98;
}
return r_99;
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Arc<str> = Arc::<str>::from("");
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("f64")));
if (t_0) != 0 {
r_5 = Arc::<str>::from("type f64 has no value in the kernel's value algebra, which holds no float");
} else {
t_1 = k_strata_kernel_declared_types_names_c08aecaf(0u8);
t_2 = __nm_cat(&*(t_1), &*(Arc::<str>::from(")")));
t_3 = __nm_cat(&*(Arc::<str>::from(" is not one the kernel holds: bool, i64, string, timestamp, or a declared type (")), &*(t_2));
t_4 = __nm_cat(&*(a0), &*(t_3));
r_5 = __nm_cat(&*(Arc::<str>::from("type ")), &*(t_4));
}
return r_5;
}

pub fn k_strata_kernel_settings_view_argument_pro_ad5724a0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_ac72a09a {
return k_strata_kernel_definitions_setting_refere_52ff3485_u(a0, a1);
}

