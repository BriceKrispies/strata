#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_types::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;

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
pub f_3: Arc<String>,
pub f_4: Tstd_Set_284063f7,
}

impl Tstrata_kernel_definitions_StepCheck {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_definitions_StepCheck { f_0: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_1: Tstd_Set_a4e5261e { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_32c06dab { f_0: Arc::new(Vec::new()) }, f_3: Arc::new(String::new()), f_4: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_duties_Separation {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: Arc<String>,
pub f_3: Arc<String>,
pub f_4: Arc<String>,
}

impl Tstrata_kernel_duties_Separation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_duties_Separation { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: Arc::new(String::new()), f_3: Arc::new(String::new()), f_4: Arc::new(String::new()) } }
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
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Failure { f_0: Tstrata_types_Check { f_0: Arc::new(String::new()), f_1: 0u8, f_2: Arc::new(String::new()) }, f_1: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_rules_Lookup {
pub f_0: Tstrata_types_TenantState,
pub f_1: Tstrata_types_Coverage,
}

impl Tstrata_kernel_rules_Lookup {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_rules_Lookup { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) } } }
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
let mut v_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_6: u64 = 0u64;
let mut v_7: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_8: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_9: u8 = 0u8;
t_0 = k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0();
t_1 = k_strata_types_Shape_eq_003b5d33_u(a0.clone(), t_0);
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_k96489b07();
}
__nm_Tstrata_types_FieldType::C1 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef();
}
__nm_Tstrata_types_FieldType::C2 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_k1cb81d32();
}
__nm_Tstrata_types_FieldType::C3 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_k27c11d8b();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_2 = __f0;
v_3 = __f1;
r_8 = k_strata_kernel_computed_fits_83818c92_u_kf50227c4();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_4 = __f0;
r_8 = k_strata_kernel_computed_fits_83818c92_u_keb11008a();
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
r_8 = k_strata_kernel_computed_fits_83818c92_u_k96489b07();
}
__nm_Tstrata_types_FieldType::C7 => {
r_8 = k_strata_kernel_computed_fits_83818c92_u_k96489b07();
}
_ => {
__nm_trap();
}
}
}
t_9 = k_strata_types_Shape_eq_003b5d33_u(a0, r_8);
return ((t_1) | (t_9));
}

fn k_strata_kernel_computed_fits_83818c92_u_k1cb81d32__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_k1cb81d32() -> Tstrata_types_Shape { __nm_konst(16887722658426680036u64, "k_strata_kernel_computed_fits_83818c92_u_k1cb81d32", k_strata_kernel_computed_fits_83818c92_u_k1cb81d32__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_k27c11d8b__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_k27c11d8b() -> Tstrata_types_Shape { __nm_konst(17111307618185734990u64, "k_strata_kernel_computed_fits_83818c92_u_k27c11d8b", k_strata_kernel_computed_fits_83818c92_u_k27c11d8b__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C6) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0() -> Tstrata_types_Shape { __nm_konst(2649215798856076004u64, "k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0", k_strata_kernel_computed_fits_83818c92_u_k3a7ae7c0__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_k96489b07__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_k96489b07() -> Tstrata_types_Shape { __nm_konst(3096013735608885140u64, "k_strata_kernel_computed_fits_83818c92_u_k96489b07", k_strata_kernel_computed_fits_83818c92_u_k96489b07__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef() -> Tstrata_types_Shape { __nm_konst(14213482096394047636u64, "k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef", k_strata_kernel_computed_fits_83818c92_u_kaa91e5ef__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_keb11008a__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_keb11008a() -> Tstrata_types_Shape { __nm_konst(2820404978607233720u64, "k_strata_kernel_computed_fits_83818c92_u_keb11008a", k_strata_kernel_computed_fits_83818c92_u_keb11008a__nm_init) }

fn k_strata_kernel_computed_fits_83818c92_u_kf50227c4__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
}

pub fn k_strata_kernel_computed_fits_83818c92_u_kf50227c4() -> Tstrata_types_Shape { __nm_konst(3833605394423440186u64, "k_strata_kernel_computed_fits_83818c92_u_kf50227c4", k_strata_kernel_computed_fits_83818c92_u_kf50227c4__nm_init) }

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
t_1 = k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc();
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

fn k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(297171945827582246u64, "k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc", k_strata_kernel_computed_nodes_bcc8bc0d_k07c898cc__nm_init) }

pub fn k_strata_kernel_computed_problems_7588fade_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstd_Set_a4e5261e, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut r_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut r_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_37: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_38: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_39: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_40: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_41: u8 = 0u8;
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
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut v_71: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_72: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_73: Arc<String> = Arc::new(String::new());
let mut r_74: u8 = 0u8;
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut r_82: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_83: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: u8 = 0u8;
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: u8 = 0u8;
let mut t_88: u8 = 0u8;
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut r_99: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_100: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_101: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_103: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_104: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_105: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_106: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_108: u8 = 0u8;
let mut r_109: u8 = 0u8;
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
let mut r_120: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_122: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_123: Arc<String> = Arc::new(String::new());
let mut v_124: Arc<String> = Arc::new(String::new());
let mut r_125: u8 = 0u8;
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut r_133: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_134: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_135: Big = Big::default();
let mut t_136: Big = Big::default();
let mut t_137: u8 = 0u8;
let mut t_138: Big = Big::default();
let mut t_139: Big = Big::default();
let mut t_140: Big = Big::default();
let mut t_141: u64 = 0u64;
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut r_159: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_160: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_161: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_162: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_163: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_164: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_165: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_166: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_167: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_168: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut r_170: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut r_171: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_172: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_173: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_174: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_175: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut v_176: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_177: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_178: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_179: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_180: u8 = 0u8;
let mut r_181: u8 = 0u8;
let mut r_182: u8 = 0u8;
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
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
let mut r_196: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_197: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_198: Arc<String> = Arc::new(String::new());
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
let mut t_215: Arc<String> = Arc::new(String::new());
let mut v_216: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut v_224: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_225: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_226: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_227: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_228: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_229: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_230: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_231: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_232: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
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
let mut v_249: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_250: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_251: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_252: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_253: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_254: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_255: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_256: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_257: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_258: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_259: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_260: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_261: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_map_values_e3472a93(a1.f_2.clone());
t_1 = a3;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.computed.problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
{ let __nm_s = t_2.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_261 = t_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = t_2.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_7 = __f0;
r_8 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_8) != 0 {
t_9 = a1.f_0.f_0.clone();
t_10 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = t_2.f_0.f_0.clone();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_computed_problems_7588fade_u_kc79eb027();
t_15 = __nm_cat(t_13, &*{t_14});
r_16 = { let mut __t = t_1; let __v = t_15; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_16 = t_1;
}
x_17 = r_16;
if (t_2.f_4) != 0 {
t_18 = a1.f_0.f_0.clone();
t_19 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = t_2.f_0.f_0.clone();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = k_strata_kernel_computed_problems_7588fade_u_k2d902aa2();
t_24 = __nm_cat(t_22, &*{t_23});
r_25 = { let mut __t = x_17; let __v = t_24; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_25 = x_17;
}
x_26 = r_25;
if (t_2.f_3) != 0 {
t_27 = a1.f_0.f_0.clone();
t_28 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = t_2.f_0.f_0.clone();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = k_strata_kernel_computed_problems_7588fade_u_k27d78a9e();
t_33 = __nm_cat(t_31, &*{t_32});
r_34 = { let mut __t = x_26; let __v = t_33; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_34 = x_26;
}
x_35 = r_34;
t_36 = k_std_set_empty_f00da84b();
t_37 = Tstrata_kernel_expr_TypeEnv { f_0: a1.f_2.clone(), f_1: t_36, f_2: a2.clone(), f_3: a0.f_1.clone() };
t_38 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(t_37);
t_39 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(v_6.clone(), t_38);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_40 = __f0;
t_41 = k_strata_kernel_computed_fits_83818c92_u(v_40.clone(), t_2.f_2);
if (t_41) != 0 {
r_53 = x_35;
} else {
t_42 = a1.f_0.f_0.clone();
t_43 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = t_2.f_0.f_0.clone();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = k_strata_kernel_computed_problems_7588fade_u_kbc392bef();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_debug_types_Shape_d236c0b5(v_40);
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = k_strata_kernel_computed_problems_7588fade_u_k2ac62257();
t_52 = __nm_cat(t_50, &*{t_51});
r_53 = { let mut __t = x_35; let __v = t_52; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
r_63 = r_53;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_54 = __f0;
t_55 = a1.f_0.f_0.clone();
t_56 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = t_2.f_0.f_0.clone();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = k_strata_kernel_computed_problems_7588fade_u_k88b5bdef();
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = __nm_cat(t_61, &*{v_54});
r_63 = { let mut __t = x_35; let __v = t_62; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_64 = r_63;
t_65 = k_strata_kernel_computed_nodes_bcc8bc0d(v_6);
t_66 = x_64;
t_68 = 0u64;
t_69 = (t_65.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.computed.problems");
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_65[__nm_ix(t_68)].clone();
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_71 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_72 = __f0;
v_73 = __f1;
{ let __nm_s = v_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_74 = 0u8;
}
__nm_Tstrata_types_Scope::C1 => {
r_74 = 1u8;
}
__nm_Tstrata_types_Scope::C2 => {
r_74 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_74) != 0 {
t_75 = a1.f_0.f_0.clone();
t_76 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_77 = __nm_cat(t_75, &*{t_76});
t_78 = t_2.f_0.f_0.clone();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = k_strata_kernel_computed_problems_7588fade_u_k5adc810c();
t_81 = __nm_cat(t_79, &*{t_80});
r_82 = { let mut __t = t_66; let __v = t_81; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_82 = t_66;
}
x_83 = r_82;
t_84 = k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9();
t_85 = __nm_seq(&*{v_73.clone()}, &*{t_84});
t_86 = k_strata_kernel_computed_problems_7588fade_u_k813898cd();
t_87 = __nm_seq(&*{v_73.clone()}, &*{t_86});
t_88 = ((t_85) | (t_87));
if (t_88) != 0 {
t_89 = a1.f_0.f_0.clone();
t_90 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_91 = __nm_cat(t_89, &*{t_90});
t_92 = t_2.f_0.f_0.clone();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = k_strata_kernel_computed_problems_7588fade_u_k3886ab76();
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_73.clone()});
t_97 = k_strata_kernel_computed_problems_7588fade_u_k81aed4a6();
t_98 = __nm_cat(t_96, &*{t_97});
r_99 = { let mut __t = x_83; let __v = t_98; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_99 = x_83;
}
x_100 = r_99;
t_101 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_73.clone());
{ let __nm_s = t_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_102 = __f0;
t_103 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_105 = k_std_map_get_57f6cd71_u(t_103, a1.f_2.clone(), v_102);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_104 = __f0;
r_105 = k_strata_kernel_computed_problems_7588fade_u_k0e98e470();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_106 = __f0;
{ let __nm_s = v_106.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_108 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_107 = __f0;
r_108 = 1u8;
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
if (r_109) != 0 {
t_110 = a1.f_0.f_0.clone();
t_111 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = t_2.f_0.f_0.clone();
t_114 = __nm_cat(t_112, &*{t_113});
t_115 = k_strata_kernel_computed_problems_7588fade_u_k514d7585();
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = __nm_cat(t_116, &*{v_73});
t_118 = k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0();
t_119 = __nm_cat(t_117, &*{t_118});
r_120 = { let mut __t = x_100; let __v = t_119; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_120 = x_100;
}
x_121 = r_120;
r_259 = x_121;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_122 = __f0;
v_123 = __f1;
v_124 = __f2;
{ let __nm_s = v_122;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Scope::C0 => {
r_125 = 0u8;
}
__nm_Tstrata_types_Scope::C1 => {
r_125 = 1u8;
}
__nm_Tstrata_types_Scope::C2 => {
r_125 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_125) != 0 {
t_126 = a1.f_0.f_0.clone();
t_127 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_128 = __nm_cat(t_126, &*{t_127});
t_129 = t_2.f_0.f_0.clone();
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = k_strata_kernel_computed_problems_7588fade_u_k8544c806();
t_132 = __nm_cat(t_130, &*{t_131});
r_133 = { let mut __t = t_66; let __v = t_132; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_133 = t_66;
}
x_134 = r_133;
t_135 = Big::S(0i64);
t_136 = __nm_bofu(((__nm_sblen(&*{v_124.clone()})) as u128));
t_137 = __nm_blt(t_135, t_136);
t_138 = Big::S(0i64);
t_139 = Big::S(1i64);
t_140 = __nm_bofu(((__nm_sblen(&*{v_124.clone()})) as u128));
if (((__nm_blt(t_138.clone(), Big::S(0i64))) | (((__nm_blt(t_139.clone(), Big::S(0i64))) | (((__nm_blt(t_140.clone(), t_138.clone())) | (__nm_blt(__nm_bsub(t_140.clone(), t_138.clone()), t_139.clone())))))))) != 0 {
__nm_fail("strata.kernel.computed.problems", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_141 = (((__nm_btos(t_138.clone())) as u64)).wrapping_add(((__nm_btos(t_139.clone())) as u64));
if ((((((__nm_sbound(&*{v_124.clone()}, ((__nm_btos(t_138.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{v_124.clone()}, t_141)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.computed.problems", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_142 = __nm_sslice(&*{v_124.clone()}, ((__nm_btos(t_138)) as u64), ((__nm_btos(t_139)) as u64));
t_143 = k_strata_kernel_computed_problems_7588fade_u_ka84b25a5();
t_144 = __nm_seq(&*{t_142}, &*{t_143});
t_145 = ((t_137) & (t_144));
if (t_145) != 0 {
t_146 = a1.f_0.f_0.clone();
t_147 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = t_2.f_0.f_0.clone();
t_150 = __nm_cat(t_148, &*{t_149});
t_151 = k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f();
t_152 = __nm_cat(t_150, &*{t_151});
t_153 = __nm_cat(t_152, &*{v_123.clone()});
t_154 = k_strata_kernel_computed_problems_7588fade_u_k38b5f797();
t_155 = __nm_cat(t_153, &*{t_154});
t_156 = __nm_cat(t_155, &*{v_124.clone()});
t_157 = k_strata_kernel_computed_problems_7588fade_u_k02deda05();
t_158 = __nm_cat(t_156, &*{t_157});
r_159 = { let mut __t = x_134; let __v = t_158; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_159 = x_134;
}
x_160 = r_159;
t_161 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_123.clone());
{ let __nm_s = t_161;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_162 = __f0;
t_163 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_165 = k_std_map_get_57f6cd71_u(t_163, a1.f_2.clone(), v_162);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_164 = __f0;
r_165 = k_strata_kernel_computed_problems_7588fade_u_k0e98e470();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_171 = k_strata_kernel_computed_problems_7588fade_u_kbf20fb80();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_166 = __f0;
t_167 = k_strata_kernel_types_FieldType_ref_target_01044950(v_166.f_2);
{ let __nm_s = t_167;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_170 = k_strata_kernel_computed_problems_7588fade_u_kbf20fb80();
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_168 = __f0;
t_169 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_170 = k_std_map_get_72d7be2b_u(t_169, a0.f_1.clone(), v_168.f_0);
}
_ => {
__nm_trap();
}
}
}
r_171 = r_170;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_182 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_172 = __f0;
t_173 = k_strata_kernel_model_FieldId_new_e8fb91f0(v_124.clone());
{ let __nm_s = t_173;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_174 = __f0;
t_175 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_177 = k_std_map_get_57f6cd71_u(t_175, v_172.f_2, v_174);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_176 = __f0;
r_177 = k_strata_kernel_computed_problems_7588fade_u_k0e98e470();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_181 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_178 = __f0;
{ let __nm_s = v_178.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_180 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_179 = __f0;
r_180 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_181 = r_180;
}
_ => {
__nm_trap();
}
}
}
r_182 = r_181;
}
_ => {
__nm_trap();
}
}
}
if (r_182) != 0 {
t_183 = a1.f_0.f_0.clone();
t_184 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = t_2.f_0.f_0.clone();
t_187 = __nm_cat(t_185, &*{t_186});
t_188 = k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f();
t_189 = __nm_cat(t_187, &*{t_188});
t_190 = __nm_cat(t_189, &*{v_123});
t_191 = k_strata_kernel_computed_problems_7588fade_u_k2588add7();
t_192 = __nm_cat(t_190, &*{t_191});
t_193 = __nm_cat(t_192, &*{v_124});
t_194 = k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3();
t_195 = __nm_cat(t_193, &*{t_194});
r_196 = { let mut __t = x_160; let __v = t_195; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
} else {
r_196 = x_160;
}
x_197 = r_196;
r_259 = x_197;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_198 = __f0;
t_199 = a1.f_0.f_0.clone();
t_200 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_201 = __nm_cat(t_199, &*{t_200});
t_202 = t_2.f_0.f_0.clone();
t_203 = __nm_cat(t_201, &*{t_202});
t_204 = k_strata_kernel_computed_problems_7588fade_u_k8d005db2();
t_205 = __nm_cat(t_203, &*{t_204});
t_206 = __nm_cat(t_205, &*{v_198});
t_207 = k_strata_kernel_computed_problems_7588fade_u_k12d28a78();
t_208 = __nm_cat(t_206, &*{t_207});
r_259 = { let mut __t = t_66; let __v = t_208; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C4 => {
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C5 => {
t_209 = a1.f_0.f_0.clone();
t_210 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_211 = __nm_cat(t_209, &*{t_210});
t_212 = t_2.f_0.f_0.clone();
t_213 = __nm_cat(t_211, &*{t_212});
t_214 = k_strata_kernel_computed_problems_7588fade_u_k22fd1013();
t_215 = __nm_cat(t_213, &*{t_214});
r_259 = { let mut __t = t_66; let __v = t_215; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_216 = __f0;
t_217 = a1.f_0.f_0.clone();
t_218 = k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2();
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = t_2.f_0.f_0.clone();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = k_strata_kernel_computed_problems_7588fade_u_k22fd1013();
t_223 = __nm_cat(t_221, &*{t_222});
r_259 = { let mut __t = t_66; let __v = t_223; __nm_push("strata.kernel.computed.problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_224 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_225 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_226 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_227 = __f0;
v_228 = __f1;
v_229 = __f2;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_230 = __f0;
v_231 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_232 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_233 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_234 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_235 = __f0;
v_236 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_237 = __f0;
v_238 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_239 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_240 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_241 = __f0;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_242 = __f0;
v_243 = __f1;
v_244 = __f2;
v_245 = __f3;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_246 = __f0;
v_247 = __f1;
v_248 = __f2;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_249 = __f0;
v_250 = __f1;
v_251 = __f2;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_252 = __f0;
v_253 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_254 = __f0;
v_255 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_256 = __f0;
v_257 = __f1;
r_259 = t_66;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_258 = __f0;
r_259 = t_66;
}
_ => {
__nm_trap();
}
}
}
t_66 = r_259;
t_68 = (t_68).wrapping_add(1u64);
}
x_260 = t_66;
r_261 = x_260;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_261;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_computed_problems_7588fade_u_k02deda05__nm_init() -> Arc<String> {
return Arc::new(String::from(" (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k02deda05() -> Arc<String> { __nm_konst(104651908691626505u64, "k_strata_kernel_computed_problems_7588fade_u_k02deda05", k_strata_kernel_computed_problems_7588fade_u_k02deda05__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k0e98e470__nm_init() -> Tstd_Option_0e9265c3 {
return Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k0e98e470() -> Tstd_Option_0e9265c3 { __nm_konst(12426450380268882582u64, "k_strata_kernel_computed_problems_7588fade_u_k0e98e470", k_strata_kernel_computed_problems_7588fade_u_k0e98e470__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k12d28a78__nm_init() -> Arc<String> {
return Arc::new(String::from(", which no record supplies (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k12d28a78() -> Arc<String> { __nm_konst(4626445674876296105u64, "k_strata_kernel_computed_problems_7588fade_u_k12d28a78", k_strata_kernel_computed_problems_7588fade_u_k12d28a78__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2() -> Arc<String> { __nm_konst(184557767090577057u64, "k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2", k_strata_kernel_computed_problems_7588fade_u_k17bc0fe2__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k22fd1013__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads the principal or a role, so one stored value would not be right for every reader (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k22fd1013() -> Arc<String> { __nm_konst(12221274815038504891u64, "k_strata_kernel_computed_problems_7588fade_u_k22fd1013", k_strata_kernel_computed_problems_7588fade_u_k22fd1013__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k2588add7__nm_init() -> Arc<String> {
return Arc::new(String::from(" to computed field "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k2588add7() -> Arc<String> { __nm_konst(12639259091055118883u64, "k_strata_kernel_computed_problems_7588fade_u_k2588add7", k_strata_kernel_computed_problems_7588fade_u_k2588add7__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k27d78a9e__nm_init() -> Arc<String> {
return Arc::new(String::from(": a computed field cannot be required (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k27d78a9e() -> Arc<String> { __nm_konst(9160070743660850341u64, "k_strata_kernel_computed_problems_7588fade_u_k27d78a9e", k_strata_kernel_computed_problems_7588fade_u_k27d78a9e__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k2ac62257__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the type of the field does not hold"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k2ac62257() -> Arc<String> { __nm_konst(3606308895437452576u64, "k_strata_kernel_computed_problems_7588fade_u_k2ac62257", k_strata_kernel_computed_problems_7588fade_u_k2ac62257__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k2d902aa2__nm_init() -> Arc<String> {
return Arc::new(String::from(": a computed field cannot be unique (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k2d902aa2() -> Arc<String> { __nm_konst(11138223575800276531u64, "k_strata_kernel_computed_problems_7588fade_u_k2d902aa2", k_strata_kernel_computed_problems_7588fade_u_k2d902aa2__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k3886ab76__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k3886ab76() -> Arc<String> { __nm_konst(8434715555561827350u64, "k_strata_kernel_computed_problems_7588fade_u_k3886ab76", k_strata_kernel_computed_problems_7588fade_u_k3886ab76__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k38b5f797__nm_init() -> Arc<String> {
return Arc::new(String::from(" to the system attribute "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k38b5f797() -> Arc<String> { __nm_konst(1911058819773882434u64, "k_strata_kernel_computed_problems_7588fade_u_k38b5f797", k_strata_kernel_computed_problems_7588fade_u_k38b5f797__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k514d7585__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads computed field "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k514d7585() -> Arc<String> { __nm_konst(16809189059218261305u64, "k_strata_kernel_computed_problems_7588fade_u_k514d7585", k_strata_kernel_computed_problems_7588fade_u_k514d7585__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k5adc810c__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads the old or new record, which a recomputation does not have"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k5adc810c() -> Arc<String> { __nm_konst(2522658280318346560u64, "k_strata_kernel_computed_problems_7588fade_u_k5adc810c", k_strata_kernel_computed_problems_7588fade_u_k5adc810c__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k813898cd__nm_init() -> Arc<String> {
return Arc::new(String::from("$updated_at"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k813898cd() -> Arc<String> { __nm_konst(18084615254145712943u64, "k_strata_kernel_computed_problems_7588fade_u_k813898cd", k_strata_kernel_computed_problems_7588fade_u_k813898cd__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k81aed4a6__nm_init() -> Arc<String> {
return Arc::new(String::from(", which its own recomputation changes (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k81aed4a6() -> Arc<String> { __nm_konst(15618154556348959412u64, "k_strata_kernel_computed_problems_7588fade_u_k81aed4a6", k_strata_kernel_computed_problems_7588fade_u_k81aed4a6__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k8544c806__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed follows a reference of the old or new record, which a recomputation does not have"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k8544c806() -> Arc<String> { __nm_konst(6632228704214280016u64, "k_strata_kernel_computed_problems_7588fade_u_k8544c806", k_strata_kernel_computed_problems_7588fade_u_k8544c806__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k88b5bdef__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed: "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k88b5bdef() -> Arc<String> { __nm_konst(18006821475570173911u64, "k_strata_kernel_computed_problems_7588fade_u_k88b5bdef", k_strata_kernel_computed_problems_7588fade_u_k88b5bdef__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_k8d005db2__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed reads parameter "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_k8d005db2() -> Arc<String> { __nm_konst(9330262567768055649u64, "k_strata_kernel_computed_problems_7588fade_u_k8d005db2", k_strata_kernel_computed_problems_7588fade_u_k8d005db2__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_ka84b25a5__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_ka84b25a5() -> Arc<String> { __nm_konst(10404505568414588377u64, "k_strata_kernel_computed_problems_7588fade_u_ka84b25a5", k_strata_kernel_computed_problems_7588fade_u_ka84b25a5__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kbc392bef__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed is "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kbc392bef() -> Arc<String> { __nm_konst(14352363941513876302u64, "k_strata_kernel_computed_problems_7588fade_u_kbc392bef", k_strata_kernel_computed_problems_7588fade_u_kbc392bef__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kbf20fb80__nm_init() -> Tstd_Option_c840c1c2 {
return Tstd_Option_c840c1c2 { v: Arc::new(__nm_Tstd_Option_c840c1c2::C0) };
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kbf20fb80() -> Tstd_Option_c840c1c2 { __nm_konst(11157807771006972437u64, "k_strata_kernel_computed_problems_7588fade_u_kbf20fb80", k_strata_kernel_computed_problems_7588fade_u_kbf20fb80__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kc79eb027__nm_init() -> Arc<String> {
return Arc::new(String::from(": a computed field declares no default (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kc79eb027() -> Arc<String> { __nm_konst(9909835996156617950u64, "k_strata_kernel_computed_problems_7588fade_u_kc79eb027", k_strata_kernel_computed_problems_7588fade_u_kc79eb027__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9__nm_init() -> Arc<String> {
return Arc::new(String::from("$version"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9() -> Arc<String> { __nm_konst(6289312408270750085u64, "k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9", k_strata_kernel_computed_problems_7588fade_u_ke6ad01d9__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0__nm_init() -> Arc<String> {
return Arc::new(String::from("; a computed field reads stored fields only (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0() -> Arc<String> { __nm_konst(15667654540952059532u64, "k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0", k_strata_kernel_computed_problems_7588fade_u_kf2e7d7a0__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f__nm_init() -> Arc<String> {
return Arc::new(String::from(": computed follows "));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f() -> Arc<String> { __nm_konst(14379831612337670433u64, "k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f", k_strata_kernel_computed_problems_7588fade_u_kf39f9b4f__nm_init) }

fn k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3__nm_init() -> Arc<String> {
return Arc::new(String::from("; it reads stored fields only (D-8307)"));
}

pub fn k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3() -> Arc<String> { __nm_konst(6387041247195218023u64, "k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3", k_strata_kernel_computed_problems_7588fade_u_kf9dc0be3__nm_init) }

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_1: Arc<Vec<Tstd_Tuple2_cd9fd621>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut v_3: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut r_4: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut x_15: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_29: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_30: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_32: u8 = 0u8;
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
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
let mut r_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_47: Arc<String> = Arc::new(String::new());
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_58: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_59: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_61: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_62: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_63: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_64: u8 = 0u8;
let mut r_65: u8 = 0u8;
let mut r_66: u8 = 0u8;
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
let mut r_78: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_79: Arc<String> = Arc::new(String::new());
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_82: Arc<String> = Arc::new(String::new());
let mut v_83: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_84: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_85: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut v_88: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_89: Arc<String> = Arc::new(String::new());
let mut v_90: Arc<String> = Arc::new(String::new());
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Arc<String> = Arc::new(String::new());
let mut v_93: Arc<String> = Arc::new(String::new());
let mut v_94: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_95: Arc<String> = Arc::new(String::new());
let mut v_96: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_97: Arc<String> = Arc::new(String::new());
let mut v_98: Arc<String> = Arc::new(String::new());
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_100: Arc<String> = Arc::new(String::new());
let mut v_101: Arc<String> = Arc::new(String::new());
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_104: Arc<String> = Arc::new(String::new());
let mut v_105: Arc<String> = Arc::new(String::new());
let mut v_106: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_107: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_108: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_109: Arc<String> = Arc::new(String::new());
let mut v_110: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_111: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_115: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_116: u64 = 0u64;
let mut t_117: u64 = 0u64;
let mut t_119: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_120: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: u64 = 0u64;
let mut t_124: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_126: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_127: u64 = 0u64;
let mut t_128: u64 = 0u64;
let mut t_130: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_131: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_132: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_133: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_134: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_135: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_137: u8 = 0u8;
let mut r_138: u8 = 0u8;
let mut r_139: u8 = 0u8;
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
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut r_155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_156: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_157: Tstd_Tuple2_cd9fd621 = Tstd_Tuple2_cd9fd621::__nm_zero();
let mut t_158: u64 = 0u64;
let mut t_159: u64 = 0u64;
let mut t_161: Tstd_Map_24ea284f = Tstd_Map_24ea284f::__nm_zero();
let mut t_162: Arc<Vec<Tstrata_types_AutomationStepDef>> = Arc::new(Vec::new());
let mut t_163: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_164: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_165: u64 = 0u64;
let mut t_166: u64 = 0u64;
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_170: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_171: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_172: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_173: u64 = 0u64;
let mut t_174: u64 = 0u64;
let mut t_176: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_177: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_178: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_179: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_180: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_181: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_182: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_183: u8 = 0u8;
let mut r_184: u8 = 0u8;
let mut r_185: u8 = 0u8;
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
let mut r_197: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_198: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_199: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_200: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_201: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_202: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_203: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_204: u64 = 0u64;
let mut t_205: u64 = 0u64;
let mut t_207: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_208: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_210: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_211: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_212: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_213: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_214: u8 = 0u8;
let mut r_215: u8 = 0u8;
let mut r_216: u8 = 0u8;
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut t_219: Arc<String> = Arc::new(String::new());
let mut t_220: Arc<String> = Arc::new(String::new());
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Arc<String> = Arc::new(String::new());
let mut t_223: Arc<String> = Arc::new(String::new());
let mut t_224: Arc<String> = Arc::new(String::new());
let mut t_225: Arc<String> = Arc::new(String::new());
let mut t_226: Arc<String> = Arc::new(String::new());
let mut t_227: Arc<String> = Arc::new(String::new());
let mut r_228: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_229: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_230: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_231: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_232: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_233: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_234: Arc<String> = Arc::new(String::new());
let mut v_235: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_236: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_237: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_238: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_239: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_240: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_241: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_242: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_243: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_244: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_245: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_246: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_247: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_248: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_249: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_250: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_251: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_252: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_253: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_254: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_255: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_256: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_257: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_258: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_259: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_260: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_261: u32 = 0u32;
let mut v_262: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_263: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_264: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_265: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_266: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_267: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_268: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_269: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_1 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_entries_1ebcd521(v_0);
}
_ => {
__nm_trap();
}
}
}
t_2 = k_std_map_values_c92b1204(a0.f_7);
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_4 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_3 = __f0;
r_4 = k_std_map_values_bea09c15(v_3);
}
_ => {
__nm_trap();
}
}
}
t_5 = a1;
t_7 = 0u64;
t_8 = (r_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = r_4[__nm_ix(t_7)].clone();
t_10 = t_5;
t_12 = 0u64;
t_13 = (t_6.f_6.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_6.f_6[__nm_ix(t_12)].clone();
x_15 = t_11;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
t_19 = k_std_map_keys_3954ef05(v_18);
t_20 = t_10;
t_22 = 0u64;
t_23 = (t_19.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_19[__nm_ix(t_22)].clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_map_get_72d7be2b_u(t_25, a0.f_1.clone(), v_17.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_27 = __f0;
t_28 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_29 = k_std_map_get_57f6cd71_u(t_28, v_27.f_2, t_21.clone());
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_30 = __f0;
{ let __nm_s = v_30.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_32 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_31 = __f0;
r_32 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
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
if (r_34) != 0 {
t_35 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3();
t_36 = t_6.f_0.f_0.clone();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = __nm_cat(t_39, &*{v_17.f_0.clone()});
t_41 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = __nm_cat(t_42, &*{t_21.f_0});
t_44 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_45 = __nm_cat(t_43, &*{t_44});
r_46 = { let mut __t = t_20; let __v = t_45; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_46 = t_20;
}
t_20 = r_46;
t_22 = (t_22).wrapping_add(1u64);
}
r_113 = t_20;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_47 = __f0;
v_48 = __f1;
v_49 = __f2;
v_50 = __f3;
t_51 = k_std_map_keys_3954ef05(v_50);
t_52 = t_10;
t_54 = 0u64;
t_55 = (t_51.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_51[__nm_ix(t_54)].clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_58 = k_std_map_get_72d7be2b_u(t_57, a0.f_1.clone(), v_48.clone());
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_66 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_59 = __f0;
t_60 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_61 = k_std_map_get_57f6cd71_u(t_60, v_59.f_2, t_53.clone());
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_65 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_62 = __f0;
{ let __nm_s = v_62.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_64 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_63 = __f0;
r_64 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
if (r_66) != 0 {
t_67 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3();
t_68 = t_6.f_0.f_0.clone();
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = __nm_cat(t_71, &*{v_48.f_0.clone()});
t_73 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = __nm_cat(t_74, &*{t_53.f_0});
t_76 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_77 = __nm_cat(t_75, &*{t_76});
r_78 = { let mut __t = t_52; let __v = t_77; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_78 = t_52;
}
t_52 = r_78;
t_54 = (t_54).wrapping_add(1u64);
}
r_113 = t_52;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_79 = __f0;
v_80 = __f1;
v_81 = __f2;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_82 = __f0;
v_83 = __f1;
v_84 = __f2;
v_85 = __f3;
v_86 = __f4;
v_87 = __f5;
v_88 = __f6;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_89 = __f0;
v_90 = __f1;
v_91 = __f2;
v_92 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
v_96 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_97 = __f0;
v_98 = __f1;
v_99 = __f2;
v_100 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_101 = __f0;
v_102 = __f1;
v_103 = __f2;
v_104 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_105 = __f0;
v_106 = __f1;
v_107 = __f2;
v_108 = __f3;
r_113 = t_10;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_109 = __f0;
v_110 = __f1;
v_111 = __f2;
v_112 = __f3;
r_113 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_113;
t_12 = (t_12).wrapping_add(1u64);
}
t_5 = t_10;
t_7 = (t_7).wrapping_add(1u64);
}
t_114 = t_5;
t_116 = 0u64;
t_117 = (t_2.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
t_115 = t_2[__nm_ix(t_116)].clone();
t_119 = t_114;
t_121 = 0u64;
t_122 = (t_115.f_4.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = t_115.f_4[__nm_ix(t_121)].clone();
t_124 = k_std_map_keys_3954ef05(t_120.f_4);
t_125 = t_119;
t_127 = 0u64;
t_128 = (t_124.len() as u64);
'l_L_129: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_127) >= (t_128)) as u8)) != 0 {
break 'l_L_129;
} else {
}
t_126 = t_124[__nm_ix(t_127)].clone();
t_130 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_131 = k_std_map_get_72d7be2b_u(t_130, a0.f_1.clone(), t_115.f_1.clone());
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_139 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_132 = __f0;
t_133 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_134 = k_std_map_get_57f6cd71_u(t_133, v_132.f_2, t_126.clone());
{ let __nm_s = t_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_138 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_135 = __f0;
{ let __nm_s = v_135.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_137 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_136 = __f0;
r_137 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_138 = r_137;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_138;
}
_ => {
__nm_trap();
}
}
}
if (r_139) != 0 {
t_140 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480();
t_141 = t_115.f_0.f_0.clone();
t_142 = __nm_cat(t_140, &*{t_141});
t_143 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = __nm_cat(t_144, &*{t_120.f_0.clone()});
t_146 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618();
t_147 = __nm_cat(t_145, &*{t_146});
t_148 = t_115.f_1.f_0.clone();
t_149 = __nm_cat(t_147, &*{t_148});
t_150 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = __nm_cat(t_151, &*{t_126.f_0});
t_153 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_154 = __nm_cat(t_152, &*{t_153});
r_155 = { let mut __t = t_125; let __v = t_154; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_155 = t_125;
}
t_125 = r_155;
t_127 = (t_127).wrapping_add(1u64);
}
t_119 = t_125;
t_121 = (t_121).wrapping_add(1u64);
}
t_114 = t_119;
t_116 = (t_116).wrapping_add(1u64);
}
t_156 = t_114;
t_158 = 0u64;
t_159 = (r_1.len() as u64);
'l_L_160: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_158) >= (t_159)) as u8)) != 0 {
break 'l_L_160;
} else {
}
t_157 = r_1[__nm_ix(t_158)].clone();
t_161 = t_157.f_1.f_5;
t_162 = k_std_map_values_f9310c84(t_161);
t_163 = t_156;
t_165 = 0u64;
t_166 = (t_162.len() as u64);
'l_L_167: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_165) >= (t_166)) as u8)) != 0 {
break 'l_L_167;
} else {
}
t_164 = t_162[__nm_ix(t_165)].clone();
{ let __nm_s = t_164.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_168 = __f0;
v_169 = __f1;
t_170 = k_std_map_keys_3954ef05(v_169);
t_171 = t_163;
t_173 = 0u64;
t_174 = (t_170.len() as u64);
'l_L_175: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_173) >= (t_174)) as u8)) != 0 {
break 'l_L_175;
} else {
}
t_172 = t_170[__nm_ix(t_173)].clone();
t_176 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_177 = k_std_map_get_72d7be2b_u(t_176, a0.f_1.clone(), v_168.clone());
{ let __nm_s = t_177;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_185 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_178 = __f0;
t_179 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_180 = k_std_map_get_57f6cd71_u(t_179, v_178.f_2, t_172.clone());
{ let __nm_s = t_180;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_184 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_181 = __f0;
{ let __nm_s = v_181.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_183 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_182 = __f0;
r_183 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_184 = r_183;
}
_ => {
__nm_trap();
}
}
}
r_185 = r_184;
}
_ => {
__nm_trap();
}
}
}
if (r_185) != 0 {
t_186 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b();
t_187 = t_157.f_0.f_0.clone();
t_188 = __nm_cat(t_186, &*{t_187});
t_189 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_190 = __nm_cat(t_188, &*{t_189});
t_191 = __nm_cat(t_190, &*{v_168.f_0.clone()});
t_192 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_193 = __nm_cat(t_191, &*{t_192});
t_194 = __nm_cat(t_193, &*{t_172.f_0});
t_195 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_196 = __nm_cat(t_194, &*{t_195});
r_197 = { let mut __t = t_171; let __v = t_196; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_197 = t_171;
}
t_171 = r_197;
t_173 = (t_173).wrapping_add(1u64);
}
r_269 = t_171;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_198 = __f0;
v_199 = __f1;
v_200 = __f2;
t_201 = k_std_map_keys_3954ef05(v_200);
t_202 = t_163;
t_204 = 0u64;
t_205 = (t_201.len() as u64);
'l_L_206: loop {
__nm_tick("strata.kernel.computed.writer_problems");
if ((((t_204) >= (t_205)) as u8)) != 0 {
break 'l_L_206;
} else {
}
t_203 = t_201[__nm_ix(t_204)].clone();
t_207 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_208 = k_std_map_get_72d7be2b_u(t_207, a0.f_1.clone(), v_198.clone());
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_216 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_209 = __f0;
t_210 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_211 = k_std_map_get_57f6cd71_u(t_210, v_209.f_2, t_203.clone());
{ let __nm_s = t_211;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_215 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_212 = __f0;
{ let __nm_s = v_212.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_214 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_213 = __f0;
r_214 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_215 = r_214;
}
_ => {
__nm_trap();
}
}
}
r_216 = r_215;
}
_ => {
__nm_trap();
}
}
}
if (r_216) != 0 {
t_217 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b();
t_218 = t_157.f_0.f_0.clone();
t_219 = __nm_cat(t_217, &*{t_218});
t_220 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9();
t_221 = __nm_cat(t_219, &*{t_220});
t_222 = __nm_cat(t_221, &*{v_198.f_0.clone()});
t_223 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06();
t_224 = __nm_cat(t_222, &*{t_223});
t_225 = __nm_cat(t_224, &*{t_203.f_0});
t_226 = k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849();
t_227 = __nm_cat(t_225, &*{t_226});
r_228 = { let mut __t = t_202; let __v = t_227; __nm_push("strata.kernel.computed.writer_problems", &mut __t, __v); __t };
} else {
r_228 = t_202;
}
t_202 = r_228;
t_204 = (t_204).wrapping_add(1u64);
}
r_269 = t_202;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_229 = __f0;
v_230 = __f1;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_231 = __f0;
v_232 = __f1;
v_233 = __f2;
v_234 = __f3;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_235 = __f0;
v_236 = __f1;
v_237 = __f2;
v_238 = __f3;
v_239 = __f4;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_240 = __f0;
v_241 = __f1;
v_242 = __f2;
v_243 = __f3;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_244 = __f0;
v_245 = __f1;
v_246 = __f2;
v_247 = __f3;
v_248 = __f4;
v_249 = __f5;
v_250 = __f6;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_251 = __f0;
v_252 = __f1;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_253 = __f0;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_254 = __f0;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_255 = __f0;
v_256 = __f1;
v_257 = __f2;
v_258 = __f3;
v_259 = __f4;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_260 = __f0;
v_261 = __f1;
v_262 = __f2;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_263 = __f0;
v_264 = __f1;
v_265 = __f2;
v_266 = __f3;
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_269 = t_163;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_267 = __f0;
v_268 = __f1;
r_269 = t_163;
}
_ => {
__nm_trap();
}
}
}
t_163 = r_269;
t_165 = (t_165).wrapping_add(1u64);
}
t_156 = t_163;
t_158 = (t_158).wrapping_add(1u64);
}
return t_156;
}

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618__nm_init() -> Arc<String> {
return Arc::new(String::from(": sets computed field "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618() -> Arc<String> { __nm_konst(9646809567214456211u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k04f0a618__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40__nm_init() -> Arc<Vec<Tstd_Tuple2_cd9fd621>> {
return Arc::new(Vec::<Tstd_Tuple2_cd9fd621>::new());
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40() -> Arc<Vec<Tstd_Tuple2_cd9fd621>> { __nm_konst(17477877268422901127u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k0e9d4f40__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480() -> Arc<String> { __nm_konst(11897408936768284698u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k598e2480__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationDef>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationDef>::new());
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a() -> Arc<Vec<Tstrata_types_TenantOperationDef>> { __nm_konst(10146397051091192728u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k78e4283a__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06() -> Arc<String> { __nm_konst(9702027962762751495u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k80093d06__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9__nm_init() -> Arc<String> {
return Arc::new(String::from(": writes computed field "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9() -> Arc<String> { __nm_konst(13695288976794001761u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k854ab6d9__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849__nm_init() -> Arc<String> {
return Arc::new(String::from(" (D-8307)"));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849() -> Arc<String> { __nm_konst(340498043660229986u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k90e48849__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3__nm_init() -> Arc<String> {
return Arc::new(String::from("operation "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3() -> Arc<String> { __nm_konst(1507472167841416294u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3", k_strata_kernel_computed_writer_problems_d8ad91fd_u_k9d73c4d3__nm_init) }

fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b() -> Arc<String> { __nm_konst(10374558036266438186u64, "k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b", k_strata_kernel_computed_writer_problems_d8ad91fd_u_kfe87175b__nm_init) }

pub fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81();
}

fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("seq")); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("at")); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("hop")); __nm_push("strata.kernel.definitions.COMMON_PARAMS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81() -> Arc<Vec<Arc<String>>> { __nm_konst(9256392046951843836u64, "k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81", k_strata_kernel_definitions_COMMON_PARAMS_b057eebf_k78a89a81__nm_init) }

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9(mut a0: u8) -> Arc<String> {
return k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc();
}

fn k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-post"));
}

pub fn k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc() -> Arc<String> { __nm_konst(5329639941731607694u64, "k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc", k_strata_kernel_definitions_LEDGER_POST_63c785e9_k36a4bafc__nm_init) }

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_AutomationStep, mut a3: Tstrata_kernel_expr_TypeEnv, mut a4: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_4: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut x_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut x_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_21: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_22: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_24: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_27: Big = Big::default();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut v_31: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_32: Big = Big::default();
let mut x_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut r_37: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut r_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_47: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_48: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_52: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_53: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_54: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_55: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_57: u8 = 0u8;
let mut v_58: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_59: u8 = 0u8;
let mut t_60: u8 = 0u8;
let mut t_61: Arc<String> = Arc::new(String::new());
let mut r_62: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut r_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_67: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_68: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_69: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_72: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
let mut r_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_78: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_79: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_80: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_81: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_82: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_83: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_84: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_85: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_86: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut t_87: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_89: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut t_90: u64 = 0u64;
let mut t_91: u64 = 0u64;
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut v_95: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_96: Big = Big::default();
let mut t_97: u64 = 0u64;
let mut t_98: u8 = 0u8;
let mut t_99: u64 = 0u64;
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: Arc<String> = Arc::new(String::new());
let mut r_103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_104: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_105: Arc<String> = Arc::new(String::new());
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_108: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_109: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_110: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_111: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_113: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_116: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut v_117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_118: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_122: Arc<String> = Arc::new(String::new());
let mut x_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_124: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_125: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_126: u8 = 0u8;
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut r_130: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_131: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut r_132: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut v_135: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_136: u32 = 0u32;
let mut v_137: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_138: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_139: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_140: Big = Big::default();
let mut t_141: u32 = 0u32;
let mut t_142: u8 = 0u8;
let mut t_143: u32 = 0u32;
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<String> = Arc::new(String::new());
let mut r_147: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_148: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_149: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_150: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_151: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_152: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_153: u8 = 0u8;
let mut t_154: u8 = 0u8;
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut r_158: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_159: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_160: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_161 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1, v_0, v_1, a3, a4);
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
x_5 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1.clone(), v_2, v_4, a3.clone(), a4);
t_6 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_5, a1, t_6, v_3, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_7 = __f0;
v_8 = __f1;
t_9 = k_std_map_empty_d25071cb();
x_10 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0, a1.clone(), v_7, t_9, a3.clone(), a4);
t_11 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_10, a1, t_11, v_8, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
v_15 = __f3;
t_16 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab();
x_17 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1.clone(), t_16, v_12, a3.clone(), 0u8);
t_18 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131();
x_19 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_17, a1.clone(), t_18, v_14, a3, 0u8);
t_20 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0, v_13);
r_161 = k_strata_kernel_definitions_report_85b650e6_u(t_20, a1, x_19);
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
v_24 = __f3;
v_25 = __f4;
{ let __nm_s = v_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_27 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_26 = __f0.clone();
r_27 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_29 = Big::S(0i64);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_28 = __f0.clone();
r_29 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
t_30 = __nm_badd(r_27, r_29);
{ let __nm_s = v_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_32 = Big::S(0i64);
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_33 = __nm_badd(t_30, r_32);
t_34 = Big::S(1i64);
t_35 = __nm_beq(x_33, t_34);
if (t_35) != 0 {
r_37 = a4;
} else {
t_36 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25();
r_37 = { let mut __t = a4; let __v = t_36; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
}
x_38 = r_37;
{ let __nm_s = v_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_41 = x_38;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66();
r_41 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_38, a1.clone(), t_40, v_39, a3.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
{ let __nm_s = v_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_45 = x_42;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_43 = __f0;
t_44 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f();
r_45 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_42, a1.clone(), t_44, v_43, a3, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
{ let __nm_s = v_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
r_49 = x_46;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_47 = __f0;
t_48 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0.clone(), v_47);
r_49 = k_strata_kernel_definitions_report_85b650e6_u(t_48, a1.clone(), x_46);
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
t_51 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_21);
r_161 = k_strata_kernel_definitions_report_85b650e6_u(t_51, a1, x_50);
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_52 = __f0;
v_53 = __f1;
v_54 = __f2;
v_55 = __f3;
{ let __nm_s = v_53.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_57 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_56 = __f0.clone();
r_57 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_34f1e213::C0 => {
r_59 = 0u8;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_58 = __f0.clone();
r_59 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_60 = (((r_57) == (r_59)) as u8);
if (t_60) != 0 {
t_61 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995();
r_62 = { let mut __t = a4; let __v = t_61; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_62 = a4;
}
x_63 = r_62;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = x_63;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_64 = __f0;
t_65 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66();
r_66 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_63, a1.clone(), t_65, v_64, a3.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
{ let __nm_s = v_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_34f1e213::C0 => {
r_70 = x_67;
}
__nm_Tstd_Option_34f1e213::C1(__f0) => {
v_68 = __f0;
t_69 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0.clone(), v_68);
r_70 = k_strata_kernel_definitions_report_85b650e6_u(t_69, a1.clone(), x_67);
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_52);
x_73 = k_strata_kernel_definitions_report_85b650e6_u(t_72, a1.clone(), x_71);
{ let __nm_s = v_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_76 = x_73;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_74 = __f0;
t_75 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
r_76 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_73, a1, t_75, v_74, a3, 0u8);
}
_ => {
__nm_trap();
}
}
}
r_161 = r_76;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_77 = __f0;
v_78 = __f1;
v_79 = __f2;
v_80 = __f3;
v_81 = __f4;
v_82 = __f5;
v_83 = __f6;
t_84 = k_strata_kernel_definitions_template_refer_4c76fdfb_u(a0, v_78);
r_161 = k_strata_kernel_definitions_report_85b650e6_u(t_84, a1, a4);
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_85 = __f0;
v_86 = __f1;
t_87 = k_std_map_entries_4149ab7c(v_86);
t_88 = a4;
t_90 = 0u64;
t_91 = (t_87.len() as u64);
'l_L_92: loop {
__nm_tick("strata.kernel.definitions.action_problems");
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = t_87[__nm_ix(t_90)].clone();
t_93 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2();
t_94 = __nm_cat(t_93, &*{t_89.f_0});
t_88 = k_strata_kernel_definitions_check_expr_f11bd369_u(t_88, a1.clone(), t_94, t_89.f_1, a3.clone(), 0u8);
t_90 = (t_90).wrapping_add(1u64);
}
r_161 = t_88;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_95 = __f0;
t_96 = Big::S(0i64);
if (((__nm_blt(t_96.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_96.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.action_problems", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_97 = ((__nm_btos(t_96)) as u64);
t_98 = (((v_95.f_0.clone()) == (t_97)) as u8);
t_99 = k_strata_kernel_limits_MAX_WAIT_MS_426370d3(0u8);
t_100 = (((t_99) < (v_95.f_0)) as u8);
t_101 = ((t_98) | (t_100));
if (t_101) != 0 {
t_102 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee();
r_103 = { let mut __t = a4; let __v = t_102; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_103 = a4;
}
r_161 = r_103;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_104 = __f0;
t_105 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98();
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1, t_105, v_104, a3, 0u8);
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_106 = __f0;
v_107 = __f1;
v_108 = __f2;
v_109 = __f3;
v_110 = __f4;
{ let __nm_s = v_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
{ let __nm_s = v_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_111 = k_std_map_empty_709d5aea();
r_116 = Tstd_Tuple2_4f77ba47 { f_0: t_111, f_1: a4 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_112 = __f0;
t_113 = k_std_map_empty_709d5aea();
t_114 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca();
t_115 = { let mut __t = a4; let __v = t_114; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
r_116 = Tstd_Tuple2_4f77ba47 { f_0: t_113, f_1: t_115 };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_116;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_117 = __f0;
{ let __nm_s = v_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_118 = k_std_map_empty_709d5aea();
t_119 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca();
t_120 = { let mut __t = a4; let __v = t_119; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
r_131 = Tstd_Tuple2_4f77ba47 { f_0: t_118, f_1: t_120 };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_121 = __f0;
t_122 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea();
x_123 = k_strata_kernel_definitions_check_expr_f11bd369_u(a4, a1.clone(), t_122, v_121, a3.clone(), 0u8);
t_124 = k_std_map_empty_709d5aea();
x_125 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0, v_117.clone(), t_124);
t_126 = ((x_125.f_1) ^ (1u8));
if (t_126) != 0 {
t_127 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022();
t_128 = __nm_cat(a1.clone(), &*{t_127});
t_129 = __nm_cat(t_128, &*{v_117.f_0});
r_130 = { let mut __t = x_123; let __v = t_129; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_130 = x_123;
}
r_131 = Tstd_Tuple2_4f77ba47 { f_0: x_125.f_0, f_1: r_130 };
}
_ => {
__nm_trap();
}
}
}
r_132 = r_131;
}
_ => {
__nm_trap();
}
}
}
t_133 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad();
t_134 = Tstrata_kernel_expr_TypeEnv { f_0: r_132.f_0, f_1: a3.f_1, f_2: a3.f_2, f_3: a3.f_3 };
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(r_132.f_1, a1, t_133, v_106, t_134, 1u8);
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_135 = __f0;
v_136 = __f1;
v_137 = __f2;
t_138 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_135);
x_139 = k_strata_kernel_definitions_report_85b650e6_u(t_138, a1, a4);
t_140 = Big::S(0i64);
if (((__nm_blt(t_140.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_140.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.action_problems", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_141 = ((__nm_btos(t_140)) as u32);
t_142 = (((v_136) == (t_141)) as u8);
t_143 = k_strata_kernel_limits_MAX_FAN_OUT_BATCH_5533b45b(0u8);
t_144 = (((v_136) > (t_143)) as u8);
t_145 = ((t_142) | (t_144));
if (t_145) != 0 {
t_146 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a();
r_147 = { let mut __t = x_139; let __v = t_146; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_147 = x_139;
}
r_161 = r_147;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_148 = __f0;
v_149 = __f1;
v_150 = __f2;
v_151 = __f3;
t_152 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_153 = k_std_map_has_de378564_u(t_152, a0.f_6, v_148.clone());
t_154 = ((t_153) ^ (1u8));
if (t_154) != 0 {
t_155 = k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01();
t_156 = __nm_cat(a1, &*{t_155});
t_157 = __nm_cat(t_156, &*{v_148.f_0});
r_158 = { let mut __t = a4; let __v = t_157; __nm_push("strata.kernel.definitions.action_problems", &mut __t, __v); __t };
} else {
r_158 = a4;
}
r_161 = r_158;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_161 = a4;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_159 = __f0;
v_160 = __f1;
r_161 = a4;
}
_ => {
__nm_trap();
}
}
}
return r_161;
}

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995__nm_init() -> Arc<String> {
return Arc::new(String::from("a notice names exactly one of to and segment"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995() -> Arc<String> { __nm_konst(3321288223270578474u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k03141995__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f__nm_init() -> Arc<String> {
return Arc::new(String::from("address"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f() -> Arc<String> { __nm_konst(10263759159228356572u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k04831d8f__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad() -> Arc<String> { __nm_konst(16145658527253875540u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k4260cbad__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66__nm_init() -> Arc<String> {
return Arc::new(String::from("to"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66() -> Arc<String> { __nm_konst(10748824747940089030u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k56931e66__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee__nm_init() -> Arc<String> {
return Arc::new(String::from("a wait is from 1 ms to 366 days"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee() -> Arc<String> { __nm_konst(9446349287491991050u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k747810ee__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2__nm_init() -> Arc<String> {
return Arc::new(String::from("body "));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2() -> Arc<String> { __nm_konst(16108962225237628376u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k75c188e2__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131() -> Arc<String> { __nm_konst(17478948384018913649u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k7f425131__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea() -> Arc<String> { __nm_konst(7667604072093240961u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea", k_strata_kernel_definitions_action_problem_2aef0e8b_u_k8e9461ea__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown policy "));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01() -> Arc<String> { __nm_konst(300332869380588006u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kc8080c01__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98() -> Arc<String> { __nm_konst(11275658164373067501u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98", k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke0b7cc98__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab() -> Arc<String> { __nm_konst(4509702807240661177u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab", k_strata_kernel_definitions_action_problem_2aef0e8b_u_ke9668fab__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a__nm_init() -> Arc<String> {
return Arc::new(String::from("a fan-out batch is from 1 to 100"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a() -> Arc<String> { __nm_konst(6154001485496140325u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kee49761a__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25__nm_init() -> Arc<String> {
return Arc::new(String::from("a mail names exactly one of to, address and segment"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25() -> Arc<String> { __nm_konst(7325015665698917009u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kf0e83b25__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca__nm_init() -> Arc<String> {
return Arc::new(String::from("a branch names both an object type and a record, or neither"));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca() -> Arc<String> { __nm_konst(7321215060250413729u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kfc560dca__nm_init) }

fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022() -> Arc<String> { __nm_konst(523236661933885619u64, "k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022", k_strata_kernel_definitions_action_problem_2aef0e8b_u_kff4c4022__nm_init) }

pub fn k_strata_kernel_definitions_all_steps_a0492d2e(mut a0: Arc<Vec<Tstrata_types_TenantOperationStep>>) -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_14: Arc<String> = Arc::new(String::new());
let mut v_15: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_19: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_20: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_22: Arc<String> = Arc::new(String::new());
let mut v_23: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_24: Arc<String> = Arc::new(String::new());
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: Arc<String> = Arc::new(String::new());
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Arc<String> = Arc::new(String::new());
let mut v_41: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_50: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_14 = __f0;
v_15 = __f1;
v_16 = __f2;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
v_21 = __f4;
v_22 = __f5;
v_23 = __f6;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
v_27 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_28 = __f0;
v_29 = __f1;
v_30 = __f2;
v_31 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_32 = __f0;
v_33 = __f1;
v_34 = __f2;
v_35 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
v_39 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_40 = __f0;
v_41 = __f1;
v_42 = __f2;
v_43 = __f3;
t_44 = k_strata_kernel_definitions_all_steps_a0492d2e(v_42);
t_45 = k_strata_kernel_definitions_all_steps_a0492d2e(v_43);
r_50 = k_std_array_concat_3be11c0c_u(t_44, t_45);
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_46 = __f0;
v_47 = __f1;
v_48 = __f2;
v_49 = __f3;
r_50 = k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664();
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

fn k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationStep>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationStep>::new());
}

pub fn k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664() -> Arc<Vec<Tstrata_types_TenantOperationStep>> { __nm_konst(17796435727545739645u64, "k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664", k_strata_kernel_definitions_all_steps_a0492d2e_kbfa4c664__nm_init) }

pub fn k_strata_kernel_definitions_any_event_para_de22ebc2(mut a0: u8) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a();
return k_std_set_of_array_7ceb5b19_u(t_0, t_1);
}

fn k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("seq")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("at")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("hop")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("transition")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("person")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("segment")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::new(String::from("reason")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::new(String::from("owner")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::new(String::from("unit")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = Arc::new(String::from("amount")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = Arc::new(String::from("balance")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = Arc::new(String::from("balance_before")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = Arc::new(String::from("entry_sequence")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::new(String::from("setting")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = Arc::new(String::from("subject")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = Arc::new(String::from("schedule")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = Arc::new(String::from("due_at")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = Arc::new(String::from("endpoint")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = Arc::new(String::from("event_id")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = Arc::new(String::from("body")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
return { let mut __t = t_21; let __v = Arc::new(String::from("kind")); __nm_push("strata.kernel.definitions.any_event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a() -> Arc<Vec<Arc<String>>> { __nm_konst(7918036484628202781u64, "k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a", k_strata_kernel_definitions_any_event_para_de22ebc2_kbcde087a__nm_init) }

pub fn k_strata_kernel_definitions_automation_par_baa4ee02(mut a0: Tstrata_types_AutomationDef) -> Tstd_Set_284063f7 {
let mut t_0: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_5: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_14: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_15: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut t_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_21: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
t_0 = k_std_map_entries_34121954(a0.f_5);
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_definitions_any_event_para_de22ebc2(0u8);
t_6 = k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571();
t_7 = k_std_set_insert_9d1a40e7_u(t_4, t_5, t_6);
t_8 = k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca();
t_9 = k_std_set_insert_9d1a40e7_u(t_3, t_7, t_8);
t_10 = k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab();
t_11 = k_std_set_insert_9d1a40e7_u(t_2, t_9, t_10);
t_12 = k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0();
t_13 = k_std_set_insert_9d1a40e7_u(t_1, t_11, t_12);
t_14 = t_13;
t_16 = 0u64;
t_17 = (t_0.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.definitions.automation_params");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_0[__nm_ix(t_16)].clone();
t_19 = t_15.f_1.f_0;
t_20 = k_strata_kernel_definitions_step_outputs_074a3eea(t_19);
t_21 = t_14;
t_23 = 0u64;
t_24 = (t_20.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.definitions.automation_params");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_20[__nm_ix(t_23)].clone();
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = t_15.f_0.f_0.clone();
t_28 = k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = __nm_cat(t_29, &*{t_22});
t_21 = k_std_set_insert_9d1a40e7_u(t_26, t_21, t_30);
t_23 = (t_23).wrapping_add(1u64);
}
t_14 = t_21;
t_16 = (t_16).wrapping_add(1u64);
}
return t_14;
}

fn k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab__nm_init() -> Arc<String> {
return Arc::new(String::from("webhook_endpoint"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab() -> Arc<String> { __nm_konst(8203280277503223715u64, "k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab", k_strata_kernel_definitions_automation_par_baa4ee02_k6bae66ab__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0__nm_init() -> Arc<String> {
return Arc::new(String::from("webhook_body"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0() -> Arc<String> { __nm_konst(3086484374876434835u64, "k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0", k_strata_kernel_definitions_automation_par_baa4ee02_k745c75f0__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca__nm_init() -> Arc<String> {
return Arc::new(String::from("webhook_event"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca() -> Arc<String> { __nm_konst(12579918884719741134u64, "k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca", k_strata_kernel_definitions_automation_par_baa4ee02_k933b2fca__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571__nm_init() -> Arc<String> {
return Arc::new(String::from("member"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571() -> Arc<String> { __nm_konst(2714381895426633607u64, "k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571", k_strata_kernel_definitions_automation_par_baa4ee02_kc1650571__nm_init) }

fn k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8__nm_init() -> Arc<String> {
return Arc::new(String::from("_"));
}

pub fn k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8() -> Arc<String> { __nm_konst(1710657696584777651u64, "k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8", k_strata_kernel_definitions_automation_par_baa4ee02_kd6edfeb8__nm_init) }

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_AutomationDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut x_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Big = Big::default();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Big = Big::default();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut r_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut x_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut r_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_40: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut t_47: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut r_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_60: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_61: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_62: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_63: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut r_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_67: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Tstd_Tuple2_f4f1e80d>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_70: Tstd_Tuple2_f4f1e80d = Tstd_Tuple2_f4f1e80d::__nm_zero();
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut x_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_80: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut t_84: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut r_90: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_91: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_92: Tstd_Option_8bec8ae4 = Tstd_Option_8bec8ae4::__nm_zero();
let mut v_93: Tstrata_types_StepRetry = Tstrata_types_StepRetry::__nm_zero();
let mut t_94: Big = Big::default();
let mut t_95: u32 = 0u32;
let mut t_96: u8 = 0u8;
let mut t_97: u32 = 0u32;
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut r_102: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_104: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_105: u64 = 0u64;
let mut r_106: u8 = 0u8;
let mut v_107: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_108: u64 = 0u64;
let mut r_109: u8 = 0u8;
let mut t_110: u8 = 0u8;
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_115: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_116: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut r_117: u8 = 0u8;
let mut r_118: u8 = 0u8;
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut r_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_124: Tstd_Option_a74aeb0f = Tstd_Option_a74aeb0f::__nm_zero();
let mut v_125: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut t_126: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_128: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_134: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_135: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_137: Arc<String> = Arc::new(String::new());
let mut v_138: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_139: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_140: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_141: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_142: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_143: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_144: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_145: Tstd_Option_34f1e213 = Tstd_Option_34f1e213::__nm_zero();
let mut v_146: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_147: Tstrata_types_MessageCategoryId = Tstrata_types_MessageCategoryId::__nm_zero();
let mut v_148: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_149: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_150: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_151: Tstd_Option_ba93b7cf = Tstd_Option_ba93b7cf::__nm_zero();
let mut v_152: Tstd_Option_d7e13fc9 = Tstd_Option_d7e13fc9::__nm_zero();
let mut v_153: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_154: Tstrata_types_Identifier = Tstrata_types_Identifier::__nm_zero();
let mut v_155: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut v_156: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_157: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_158: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_159: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_160: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_161: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_162: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_163: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_164: u32 = 0u32;
let mut v_165: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_166: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_167: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_168: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_169: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_170: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_171: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_172: u8 = 0u8;
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Big = Big::default();
let mut t_176: u64 = 0u64;
let mut t_177: u8 = 0u8;
let mut t_178: u64 = 0u64;
let mut t_179: u8 = 0u8;
let mut t_180: u8 = 0u8;
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut r_183: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_184: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_185: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_186: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_187: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut x_188: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_189: Tstrata_types_AutomationStep = Tstrata_types_AutomationStep::__nm_zero();
let mut x_190: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_191: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_193: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_194: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_195: u64 = 0u64;
let mut t_196: u64 = 0u64;
let mut t_198: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_199: u8 = 0u8;
let mut t_200: u8 = 0u8;
let mut t_201: Arc<String> = Arc::new(String::new());
let mut t_202: Arc<String> = Arc::new(String::new());
let mut t_203: Arc<String> = Arc::new(String::new());
let mut t_204: Arc<String> = Arc::new(String::new());
let mut t_205: Arc<String> = Arc::new(String::new());
let mut r_206: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_207: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_208: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_209: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_209 = a2;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_std_map_values_e7ba4442(v_0);
t_2 = a2;
t_4 = 0u64;
t_5 = (t_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_1[__nm_ix(t_4)].clone();
t_7 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09();
t_8 = t_3.f_0.f_0.clone();
x_9 = __nm_cat(t_7, &*{t_8});
t_10 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_11 = k_std_map_has_7cb01060_u(t_10, a0.f_7.clone(), t_3.f_0.clone());
if (t_11) != 0 {
t_12 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a();
t_13 = __nm_cat(x_9.clone(), &*{t_12});
r_14 = { let mut __t = t_2; let __v = t_13; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_14 = t_2;
}
x_15 = r_14;
t_16 = k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(0u8);
t_17 = k_std_map_size_a1607198(t_3.f_5.clone());
t_18 = __nm_blt(t_16, t_17);
if (t_18) != 0 {
t_19 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce();
t_20 = __nm_cat(x_9.clone(), &*{t_19});
t_21 = k_std_map_size_a1607198(t_3.f_5.clone());
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = k_strata_kernel_limits_MAX_AUTOMATION_STEP_6aa34591(0u8);
t_27 = __nm_bdec(t_26);
t_28 = __nm_cat(t_25, &*{t_27});
r_29 = { let mut __t = x_15; let __v = t_28; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_29 = x_15;
}
x_30 = r_29;
t_31 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
x_32 = k_std_map_has_03842140_u(t_31, t_3.f_5.clone(), t_3.f_4.clone());
t_33 = ((x_32) ^ (1u8));
if (t_33) != 0 {
t_34 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9();
t_35 = __nm_cat(x_9.clone(), &*{t_34});
t_36 = t_3.f_4.f_0.clone();
t_37 = __nm_cat(t_35, &*{t_36});
r_38 = { let mut __t = x_30; let __v = t_37; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_38 = x_30;
}
x_39 = r_38;
t_40 = t_3.f_2.f_0.clone();
t_41 = k_std_set_elements_7ed4fff1(t_40);
t_42 = x_39;
t_44 = 0u64;
t_45 = (t_41.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_41[__nm_ix(t_44)].clone();
t_47 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_48 = k_std_set_has_4580e789_u(t_47, a1.clone(), t_43.clone());
t_49 = ((t_48) ^ (1u8));
if (t_49) != 0 {
t_50 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4();
t_51 = __nm_cat(x_9.clone(), &*{t_50});
t_52 = __nm_cat(t_51, &*{t_43.f_0.clone()});
r_53 = { let mut __t = t_42; let __v = t_52; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_53 = t_42;
}
x_54 = r_53;
t_55 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_56 = k_strata_types_RoleId_eq_72a603d0_u(t_43, t_55);
if (t_56) != 0 {
t_57 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238();
t_58 = __nm_cat(x_9.clone(), &*{t_57});
r_59 = { let mut __t = x_54; let __v = t_58; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_59 = x_54;
}
t_42 = r_59;
t_44 = (t_44).wrapping_add(1u64);
}
x_60 = t_42;
t_61 = k_std_map_empty_709d5aea();
t_62 = k_strata_kernel_definitions_automation_par_baa4ee02(t_3.clone());
x_63 = Tstrata_kernel_expr_TypeEnv { f_0: t_61, f_1: t_62, f_2: a1.clone(), f_3: a0.f_1.clone() };
{ let __nm_s = t_3.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_66 = x_60;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_64 = __f0.clone();
t_65 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2();
r_66 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_60, x_9.clone(), t_65, v_64, x_63.clone(), 0u8);
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = k_std_map_entries_34121954(t_3.f_5.clone());
t_69 = x_67;
t_71 = 0u64;
t_72 = (t_68.len() as u64);
'l_L_73: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_71) >= (t_72)) as u8)) != 0 {
break 'l_L_73;
} else {
}
t_70 = t_68[__nm_ix(t_71)].clone();
t_74 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b();
t_75 = __nm_cat(x_9.clone(), &*{t_74});
t_76 = t_70.f_0.f_0;
x_77 = __nm_cat(t_75, &*{t_76});
t_78 = k_strata_kernel_definitions_successors_6c8b892d(t_70.f_1.clone());
t_79 = t_69;
t_81 = 0u64;
t_82 = (t_78.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = t_78[__nm_ix(t_81)].clone();
t_84 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_85 = k_std_map_has_03842140_u(t_84, t_3.f_5.clone(), t_80.clone());
t_86 = ((t_85) ^ (1u8));
if (t_86) != 0 {
t_87 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57();
t_88 = __nm_cat(x_77.clone(), &*{t_87});
t_89 = __nm_cat(t_88, &*{t_80.f_0});
r_90 = { let mut __t = t_79; let __v = t_89; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_90 = t_79;
}
t_79 = r_90;
t_81 = (t_81).wrapping_add(1u64);
}
x_91 = t_79;
t_92 = t_70.f_1.f_2.clone();
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bec8ae4::C0 => {
r_122 = x_91;
}
__nm_Tstd_Option_8bec8ae4::C1(__f0) => {
v_93 = __f0;
t_94 = Big::S(0i64);
if (((__nm_blt(t_94.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_94.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.automation_problems", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_95 = ((__nm_btos(t_94)) as u32);
t_96 = (((v_93.f_0.clone()) == (t_95)) as u8);
t_97 = k_strata_kernel_limits_MAX_STEP_ATTEMPTS_43a21dcc(0u8);
t_98 = (((v_93.f_0) > (t_97)) as u8);
t_99 = ((t_96) | (t_98));
if (t_99) != 0 {
t_100 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806();
t_101 = __nm_cat(x_77.clone(), &*{t_100});
r_102 = { let mut __t = x_91; let __v = t_101; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_102 = x_91;
}
x_103 = r_102;
{ let __nm_s = v_93.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_106 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_104 = __f0.clone();
t_105 = k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(0u8);
r_106 = (((t_105) < (v_104.f_0)) as u8);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = v_93.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_107 = __f0.clone();
t_108 = k_strata_kernel_limits_MAX_STEP_DELAY_MS_5296e9fc(0u8);
r_109 = (((t_108) < (v_107.f_0)) as u8);
}
_ => {
__nm_trap();
}
}
}
t_110 = ((r_106) | (r_109));
if (t_110) != 0 {
t_111 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f();
t_112 = __nm_cat(x_77.clone(), &*{t_111});
r_113 = { let mut __t = x_103; let __v = t_112; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_113 = x_103;
}
x_114 = r_113;
{ let __nm_s = v_93.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_118 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_115 = __f0;
{ let __nm_s = v_93.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_117 = 0u8;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_116 = __f0;
r_117 = (((v_116.f_0) < (v_115.f_0)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_118 = r_117;
}
_ => {
__nm_trap();
}
}
}
if (r_118) != 0 {
t_119 = k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b();
t_120 = __nm_cat(x_77.clone(), &*{t_119});
r_121 = { let mut __t = x_114; let __v = t_120; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_121 = x_114;
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
x_123 = r_122;
t_124 = t_70.f_1.f_3.clone();
{ let __nm_s = t_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a74aeb0f::C0 => {
r_185 = x_123;
}
__nm_Tstd_Option_a74aeb0f::C1(__f0) => {
v_125 = __f0;
t_126 = t_70.f_1.f_0.clone();
{ let __nm_s = t_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_127 = __f0;
v_128 = __f1;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_129 = __f0;
v_130 = __f1;
v_131 = __f2;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_132 = __f0;
v_133 = __f1;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_134 = __f0;
v_135 = __f1;
v_136 = __f2;
v_137 = __f3;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
v_142 = __f4;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_143 = __f0;
v_144 = __f1;
v_145 = __f2;
v_146 = __f3;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_147 = __f0;
v_148 = __f1;
v_149 = __f2;
v_150 = __f3;
v_151 = __f4;
v_152 = __f5;
v_153 = __f6;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_154 = __f0;
v_155 = __f1;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_156 = __f0;
r_172 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_157 = __f0;
r_172 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_158 = __f0;
v_159 = __f1;
v_160 = __f2;
v_161 = __f3;
v_162 = __f4;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_163 = __f0;
v_164 = __f1;
v_165 = __f2;
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_166 = __f0;
v_167 = __f1;
v_168 = __f2;
v_169 = __f3;
r_172 = 1u8;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_172 = 0u8;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_170 = __f0;
v_171 = __f1;
r_172 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_172) != 0 {
t_173 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd();
t_174 = __nm_cat(x_77.clone(), &*{t_173});
r_184 = { let mut __t = x_123; let __v = t_174; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
t_175 = Big::S(0i64);
if (((__nm_blt(t_175.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_175.clone())))) != 0 {
__nm_fail("strata.kernel.definitions.automation_problems", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_176 = ((__nm_btos(t_175)) as u64);
t_177 = (((v_125.f_0.clone()) == (t_176)) as u8);
t_178 = k_strata_kernel_limits_MAX_STEP_TIMEOUT_MS_011e3d9e(0u8);
t_179 = (((t_178) < (v_125.f_0)) as u8);
t_180 = ((t_177) | (t_179));
if (t_180) != 0 {
t_181 = k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b();
t_182 = __nm_cat(x_77.clone(), &*{t_181});
r_183 = { let mut __t = x_123; let __v = t_182; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_183 = x_123;
}
r_184 = r_183;
}
r_185 = r_184;
}
_ => {
__nm_trap();
}
}
}
x_186 = r_185;
t_187 = t_70.f_1.f_0.clone();
x_188 = k_strata_kernel_definitions_action_problem_2aef0e8b_u(a0.clone(), x_77.clone(), t_187, x_63.clone(), x_186);
t_189 = t_70.f_1.f_0;
t_69 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u(a0.clone(), t_3.clone(), x_77, t_189, x_63.clone(), x_188);
t_71 = (t_71).wrapping_add(1u64);
}
x_190 = t_69;
if (x_32) != 0 {
x_191 = k_strata_kernel_definitions_reachable_57415fd5(t_3.clone());
t_192 = k_std_map_keys_53488080(t_3.f_5);
t_193 = x_190;
t_195 = 0u64;
t_196 = (t_192.len() as u64);
'l_L_197: loop {
__nm_tick("strata.kernel.definitions.automation_problems");
if ((((t_195) >= (t_196)) as u8)) != 0 {
break 'l_L_197;
} else {
}
t_194 = t_192[__nm_ix(t_195)].clone();
t_198 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_199 = k_std_set_has_e2a6fbc2_u(t_198, x_191.clone(), t_194.clone());
t_200 = ((t_199) ^ (1u8));
if (t_200) != 0 {
t_201 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b();
t_202 = __nm_cat(x_9.clone(), &*{t_201});
t_203 = __nm_cat(t_202, &*{t_194.f_0});
t_204 = k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14();
t_205 = __nm_cat(t_203, &*{t_204});
r_206 = { let mut __t = t_193; let __v = t_205; __nm_push("strata.kernel.definitions.automation_problems", &mut __t, __v); __t };
} else {
r_206 = t_193;
}
t_193 = r_206;
t_195 = (t_195).wrapping_add(1u64);
}
r_207 = t_193;
} else {
r_207 = x_190;
}
x_208 = r_207;
t_2 = x_208;
t_4 = (t_4).wrapping_add(1u64);
}
r_209 = t_2;
}
_ => {
__nm_trap();
}
}
}
return r_209;
}

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14__nm_init() -> Arc<String> {
return Arc::new(String::from(": cannot be reached from the start step"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14() -> Arc<String> { __nm_konst(11591846962065459470u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14", k_strata_kernel_definitions_automation_pro_12d527e1_u_k07e1ae14__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2__nm_init() -> Arc<String> {
return Arc::new(String::from("run key"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2() -> Arc<String> { __nm_konst(5521112660681576538u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2", k_strata_kernel_definitions_automation_pro_12d527e1_u_k0b3848f2__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f__nm_init() -> Arc<String> {
return Arc::new(String::from(": a retry delay is longer than one day"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f() -> Arc<String> { __nm_konst(5211673158644901505u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f", k_strata_kernel_definitions_automation_pro_12d527e1_u_k4ff1077f__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4() -> Arc<String> { __nm_konst(13370140834879480038u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4", k_strata_kernel_definitions_automation_pro_12d527e1_u_k5b4ccea4__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238__nm_init() -> Arc<String> {
return Arc::new(String::from(": everyone already holds public"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238() -> Arc<String> { __nm_konst(15161431363034401246u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238", k_strata_kernel_definitions_automation_pro_12d527e1_u_k71721238__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown step "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57() -> Arc<String> { __nm_konst(15039294551273546053u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57", k_strata_kernel_definitions_automation_pro_12d527e1_u_k80324e57__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b() -> Arc<String> { __nm_konst(13271896590073738032u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b", k_strata_kernel_definitions_automation_pro_12d527e1_u_k969eb00b__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd__nm_init() -> Arc<String> {
return Arc::new(String::from(": a wait or an approval has no attempt timeout"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd() -> Arc<String> { __nm_konst(14484237505025968936u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd", k_strata_kernel_definitions_automation_pro_12d527e1_u_kca0024dd__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a__nm_init() -> Arc<String> {
return Arc::new(String::from(": the id is taken by a field workflow"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a() -> Arc<String> { __nm_konst(6217261366650920641u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a", k_strata_kernel_definitions_automation_pro_12d527e1_u_kcf40f01a__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown start step "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9() -> Arc<String> { __nm_konst(8487954326715596500u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9", k_strata_kernel_definitions_automation_pro_12d527e1_u_kd7c79da9__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1__nm_init() -> Arc<String> {
return Arc::new(String::from(" steps is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1() -> Arc<String> { __nm_konst(18321535920231533074u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1", k_strata_kernel_definitions_automation_pro_12d527e1_u_kd94710b1__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806__nm_init() -> Arc<String> {
return Arc::new(String::from(": retry attempts outside 1 to 10"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806() -> Arc<String> { __nm_konst(1530687906335548016u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806", k_strata_kernel_definitions_automation_pro_12d527e1_u_ke1b3c806__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09() -> Arc<String> { __nm_konst(27220085093131219u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09", k_strata_kernel_definitions_automation_pro_12d527e1_u_ke4d31c09__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce() -> Arc<String> { __nm_konst(15931126330901977450u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce", k_strata_kernel_definitions_automation_pro_12d527e1_u_ke6fac0ce__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b__nm_init() -> Arc<String> {
return Arc::new(String::from(": a timeout is from 1 ms to 15 minutes"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b() -> Arc<String> { __nm_konst(17078261339285046932u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b", k_strata_kernel_definitions_automation_pro_12d527e1_u_kead36a1b__nm_init) }

fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b__nm_init() -> Arc<String> {
return Arc::new(String::from(": the first retry delay is longer than the maximum delay"));
}

pub fn k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b() -> Arc<String> { __nm_konst(10231687320940301153u64, "k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b", k_strata_kernel_definitions_automation_pro_12d527e1_u_ked1b2a9b__nm_init) }

pub fn k_strata_kernel_definitions_capability_ref_7266ebaf_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut x_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut r_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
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
t_5 = k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697();
t_6 = __nm_cat(t_5, &*{a1});
r_7 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_6)) };
} else {
r_7 = k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9();
}
return r_7;
}

fn k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown capability "));
}

pub fn k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697() -> Arc<String> { __nm_konst(3705453401967076875u64, "k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697", k_strata_kernel_definitions_capability_ref_7266ebaf_u_k120da697__nm_init) }

fn k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9() -> Tstd_Option_ac72a09a { __nm_konst(18128865568296860195u64, "k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9", k_strata_kernel_definitions_capability_ref_7266ebaf_u_kdee89bf9__nm_init) }

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u(mut a0: Arc<Vec<Arc<String>>>, mut a1: Arc<String>, mut a2: Arc<String>, mut a3: Tstrata_types_Expr, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut x_1: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_2: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut r_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut r_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut r_42: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut r_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut r_61: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(a4);
x_1 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a3, t_0);
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_53 = a0;
}
__nm_Tstrata_types_Shape::C1 => {
if (a5) != 0 {
t_3 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_4 = __nm_cat(a1, &*{t_3});
t_5 = __nm_cat(t_4, &*{a2});
t_6 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = { let mut __t = a0; let __v = t_11; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_12 = a0;
}
r_53 = r_12;
}
__nm_Tstrata_types_Shape::C2 => {
if (a5) != 0 {
t_13 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_14 = __nm_cat(a1, &*{t_13});
t_15 = __nm_cat(t_14, &*{a2});
t_16 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_19 = __nm_cat(t_17, &*{t_18});
t_20 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_21 = __nm_cat(t_19, &*{t_20});
r_22 = { let mut __t = a0; let __v = t_21; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_22 = a0;
}
r_53 = r_22;
}
__nm_Tstrata_types_Shape::C3 => {
if (a5) != 0 {
t_23 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_24 = __nm_cat(a1, &*{t_23});
t_25 = __nm_cat(t_24, &*{a2});
t_26 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_31 = __nm_cat(t_29, &*{t_30});
r_32 = { let mut __t = a0; let __v = t_31; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_32 = a0;
}
r_53 = r_32;
}
__nm_Tstrata_types_Shape::C4 => {
if (a5) != 0 {
t_33 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_34 = __nm_cat(a1, &*{t_33});
t_35 = __nm_cat(t_34, &*{a2});
t_36 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_41 = __nm_cat(t_39, &*{t_40});
r_42 = { let mut __t = a0; let __v = t_41; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_42 = a0;
}
r_53 = r_42;
}
__nm_Tstrata_types_Shape::C5 => {
if (a5) != 0 {
t_43 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_44 = __nm_cat(a1, &*{t_43});
t_45 = __nm_cat(t_44, &*{a2});
t_46 = k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = k_strata_kernel_debug_types_Shape_d236c0b5(v_2);
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5();
t_51 = __nm_cat(t_49, &*{t_50});
r_52 = { let mut __t = a0; let __v = t_51; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
} else {
r_52 = a0;
}
r_53 = r_52;
}
__nm_Tstrata_types_Shape::C6 => {
r_53 = a0;
}
_ => {
__nm_trap();
}
}
}
r_61 = r_53;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_54 = __f0;
t_55 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_56 = __nm_cat(a1, &*{t_55});
t_57 = __nm_cat(t_56, &*{a2});
t_58 = k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = __nm_cat(t_59, &*{v_54});
r_61 = { let mut __t = a0; let __v = t_60; __nm_push("strata.kernel.definitions.check_expr", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_61;
}

fn k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a truth value"));
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5() -> Arc<String> { __nm_konst(17366099994904520935u64, "k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5", k_strata_kernel_definitions_check_expr_f11bd369_u_k5aec78d5__nm_init) }

fn k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91() -> Arc<String> { __nm_konst(18325328449091558480u64, "k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91", k_strata_kernel_definitions_check_expr_f11bd369_u_kac804c91__nm_init) }

fn k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac() -> Arc<String> { __nm_konst(9441466152090977713u64, "k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac", k_strata_kernel_definitions_check_expr_f11bd369_u_kc03a4dac__nm_init) }

pub fn k_strata_kernel_definitions_event_params_5bae2f93(mut a0: Tstrata_types_TriggerEvent) -> Tstd_Set_284063f7 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_23: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_36: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_43: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_46: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_51: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_3 = k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e();
t_4 = k_std_array_concat_2da9cacc_u(t_2, t_3);
r_51 = k_std_set_of_array_7ceb5b19_u(t_1, t_4);
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_9 = k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1();
t_10 = k_std_array_concat_2da9cacc_u(t_8, t_9);
r_51 = k_std_set_of_array_7ceb5b19_u(t_7, t_10);
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_14 = k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e();
t_15 = k_std_array_concat_2da9cacc_u(t_13, t_14);
r_51 = k_std_set_of_array_7ceb5b19_u(t_12, t_15);
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_19 = k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5();
t_20 = k_std_array_concat_2da9cacc_u(t_18, t_19);
r_51 = k_std_set_of_array_7ceb5b19_u(t_17, t_20);
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_24 = k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5();
t_25 = k_std_array_concat_2da9cacc_u(t_23, t_24);
r_51 = k_std_set_of_array_7ceb5b19_u(t_22, t_25);
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_29 = k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf();
t_30 = k_std_array_concat_2da9cacc_u(t_28, t_29);
r_51 = k_std_set_of_array_7ceb5b19_u(t_27, t_30);
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_34 = k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46();
t_35 = k_std_array_concat_2da9cacc_u(t_33, t_34);
r_51 = k_std_set_of_array_7ceb5b19_u(t_32, t_35);
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_36 = __f0;
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_39 = k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77();
t_40 = k_std_array_concat_2da9cacc_u(t_38, t_39);
r_51 = k_std_set_of_array_7ceb5b19_u(t_37, t_40);
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_41 = __f0;
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_44 = k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c();
t_45 = k_std_array_concat_2da9cacc_u(t_43, t_44);
r_51 = k_std_set_of_array_7ceb5b19_u(t_42, t_45);
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_46 = __f0;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_strata_kernel_definitions_COMMON_PARAMS_b057eebf(0u8);
t_49 = k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b();
t_50 = k_std_array_concat_2da9cacc_u(t_48, t_49);
r_51 = k_std_set_of_array_7ceb5b19_u(t_47, t_50);
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

fn k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("endpoint")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("event_id")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("body")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c() -> Arc<Vec<Arc<String>>> { __nm_konst(3111823293230065295u64, "k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c", k_strata_kernel_definitions_event_params_5bae2f93_k27b9be5c__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("person")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("segment")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("reason")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5() -> Arc<Vec<Arc<String>>> { __nm_konst(4466104605429622978u64, "k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5", k_strata_kernel_definitions_event_params_5bae2f93_k3709a5d5__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("transition")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1() -> Arc<Vec<Arc<String>>> { __nm_konst(2977206287377952170u64, "k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1", k_strata_kernel_definitions_event_params_5bae2f93_k609ca1c1__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("setting")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("subject")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46() -> Arc<Vec<Arc<String>>> { __nm_konst(7243319603721636926u64, "k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46", k_strata_kernel_definitions_event_params_5bae2f93_k64e78d46__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("schedule")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("due_at")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77() -> Arc<Vec<Arc<String>>> { __nm_konst(9432814171250083386u64, "k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77", k_strata_kernel_definitions_event_params_5bae2f93_k6765fa77__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("owner")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("unit")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("amount")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("balance")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("balance_before")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("entry_sequence")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
return { let mut __t = t_6; let __v = Arc::new(String::from("reason")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf() -> Arc<Vec<Arc<String>>> { __nm_konst(14352703543492719326u64, "k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf", k_strata_kernel_definitions_event_params_5bae2f93_k722deaaf__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e() -> Arc<Vec<Arc<String>>> { __nm_konst(15398226146435058289u64, "k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e", k_strata_kernel_definitions_event_params_5bae2f93_kbaf64d0e__nm_init) }

fn k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("kind")); __nm_push("strata.kernel.definitions.event_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b() -> Arc<Vec<Arc<String>>> { __nm_konst(2362251082595022076u64, "k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b", k_strata_kernel_definitions_event_params_5bae2f93_kee29c55b__nm_init) }

pub fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TriggerEvent, mut a2: Arc<String>, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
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
let mut v_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut r_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_18: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut v_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0;
r_21 = a3;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_21 = a3;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_3 = __f0;
r_21 = a3;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_4 = __f0;
t_5 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_4);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_5, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_definitions_segment_refere_274e1197_u(a0, v_6);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_7, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0, v_8);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_9, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_definitions_setting_refere_52ff3485_u(a0, v_10);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = a3;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_12 = __f0;
t_13 = k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a();
t_14 = __nm_cat(a2, &*{t_13});
t_15 = __nm_cat(t_14, &*{v_12});
r_16 = { let mut __t = a3; let __v = t_15; __nm_push("strata.kernel.definitions.event_reference_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_16;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_17 = __f0;
t_18 = k_strata_kernel_definitions_schedule_refer_46dec1a6_u(a0, v_17);
r_21 = k_strata_kernel_definitions_report_85b650e6_u(t_18, a2, a3);
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_19 = __f0;
r_21 = a3;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_20 = __f0;
r_21 = a3;
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a() -> Arc<String> { __nm_konst(1351129102250362872u64, "k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a", k_strata_kernel_definitions_event_referenc_a2a1bcfd_u_k97788f8a__nm_init) }

pub fn k_strata_kernel_definitions_expr_nodes_9ca76adc(mut a0: Tstrata_types_Expr) -> Big {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C4 => {
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C5 => {
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_119 = Big::S(1i64);
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
t_9 = Big::S(1i64);
t_10 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_8);
r_119 = __nm_badd(t_9, t_10);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0;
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
v_20 = __f0;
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
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
t_32 = Big::S(1i64);
t_33 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_30);
t_34 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_31);
t_35 = __nm_badd(t_33, t_34);
r_119 = __nm_badd(t_32, t_35);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_36 = __f0;
v_37 = __f1;
t_38 = Big::S(1i64);
t_39 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_36);
t_40 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_37);
t_41 = __nm_badd(t_39, t_40);
r_119 = __nm_badd(t_38, t_41);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_42 = __f0;
t_43 = Big::S(1i64);
t_44 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_42);
r_119 = __nm_badd(t_43, t_44);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_45 = __f0;
t_46 = Big::S(1i64);
t_47 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_45);
r_119 = __nm_badd(t_46, t_47);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_48 = __f0;
t_49 = Big::S(1i64);
t_50 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_48);
r_119 = __nm_badd(t_49, t_50);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_51 = __f0;
v_52 = __f1;
t_53 = Big::S(1i64);
t_54 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_51);
t_55 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_52);
t_56 = __nm_badd(t_54, t_55);
r_119 = __nm_badd(t_53, t_56);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_57 = __f0;
v_58 = __f1;
t_59 = Big::S(1i64);
t_60 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_57);
t_61 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_58);
t_62 = __nm_badd(t_60, t_61);
r_119 = __nm_badd(t_59, t_62);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_63 = __f0;
t_64 = Big::S(1i64);
t_65 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_63);
r_119 = __nm_badd(t_64, t_65);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_66 = __f0;
t_67 = Big::S(1i64);
t_68 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_66);
r_119 = __nm_badd(t_67, t_68);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_69 = __f0;
t_70 = Big::S(1i64);
t_71 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_69);
r_119 = __nm_badd(t_70, t_71);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_72 = __f0;
v_73 = __f1;
v_74 = __f2;
v_75 = __f3;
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
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
t_87 = Big::S(1i64);
t_88 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_84);
t_89 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_85);
t_90 = __nm_badd(t_88, t_89);
t_91 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_86);
t_92 = __nm_badd(t_90, t_91);
r_119 = __nm_badd(t_87, t_92);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
t_96 = Big::S(1i64);
t_97 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_94);
t_98 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_95);
t_99 = __nm_badd(t_97, t_98);
r_119 = __nm_badd(t_96, t_99);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_100 = __f0;
v_101 = __f1;
t_102 = Big::S(1i64);
t_103 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_100);
t_104 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_101);
t_105 = __nm_badd(t_103, t_104);
r_119 = __nm_badd(t_102, t_105);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_106 = __f0;
v_107 = __f1;
t_108 = Big::S(1i64);
t_109 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_107);
r_119 = __nm_badd(t_108, t_109);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_110 = __f0;
v_111 = __f1;
t_112 = Big::S(1i64);
t_113 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_110);
t_114 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_111);
t_115 = __nm_badd(t_113, t_114);
r_119 = __nm_badd(t_112, t_115);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_116 = __f0;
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

pub fn k_strata_kernel_definitions_find_problems_47705862_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_Expr, mut a4: Arc<String>, mut a5: Tstd_Set_284063f7, mut a6: Tstd_Set_a4e5261e, mut a7: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_6: Big = Big::default();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Big = Big::default();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c();
t_3 = __nm_cat(t_2, &*{a2.f_0});
t_4 = __nm_cat(a1, &*{t_3});
r_31 = { let mut __t = a7; let __v = t_4; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0;
x_6 = k_strata_kernel_definitions_expr_nodes_9ca76adc(a3.clone());
t_7 = k_std_str_trim_f3b21b62(a4);
t_8 = k_strata_kernel_definitions_find_problems_47705862_u_k093f9570();
t_9 = k_std_eq_str_3d2bf7a2_u(t_7, t_8);
if (t_9) != 0 {
t_10 = k_strata_kernel_definitions_find_problems_47705862_u_kff98d394();
t_11 = k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a();
t_12 = __nm_cat(a1.clone(), &*{t_11});
r_13 = { let mut __t = t_10; let __v = t_12; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
} else {
r_13 = k_strata_kernel_definitions_find_problems_47705862_u_kff98d394();
}
t_14 = k_std_array_concat_2da9cacc_u(a7, r_13);
t_15 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_16 = __nm_blt(t_15, x_6.clone());
if (t_16) != 0 {
t_17 = k_strata_kernel_definitions_find_problems_47705862_u_kff98d394();
t_18 = k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00();
t_19 = __nm_bdec(x_6);
t_20 = k_strata_kernel_definitions_find_problems_47705862_u_k04e38982();
t_21 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_22 = __nm_bdec(t_21);
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = __nm_cat(t_19, &*{t_23});
t_25 = __nm_cat(t_18, &*{t_24});
t_26 = __nm_cat(a1.clone(), &*{t_25});
r_27 = { let mut __t = t_17; let __v = t_26; __nm_push("strata.kernel.definitions.find_problems", &mut __t, __v); __t };
} else {
r_27 = k_strata_kernel_definitions_find_problems_47705862_u_kff98d394();
}
t_28 = k_std_array_concat_2da9cacc_u(t_14, r_27);
t_29 = k_strata_kernel_definitions_find_problems_47705862_u_k1332d999();
t_30 = Tstrata_kernel_expr_TypeEnv { f_0: v_5.f_2, f_1: a5, f_2: a6, f_3: a0.f_1 };
r_31 = k_strata_kernel_definitions_check_expr_f11bd369_u(t_28, a1, t_29, a3, t_30, 1u8);
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

fn k_strata_kernel_definitions_find_problems_47705862_u_k04e38982__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes, more than the maximum of "));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_k04e38982() -> Arc<String> { __nm_konst(9655543702544260892u64, "k_strata_kernel_definitions_find_problems_47705862_u_k04e38982", k_strata_kernel_definitions_find_problems_47705862_u_k04e38982__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_k093f9570__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_k093f9570() -> Arc<String> { __nm_konst(29598700792596552u64, "k_strata_kernel_definitions_find_problems_47705862_u_k093f9570", k_strata_kernel_definitions_find_problems_47705862_u_k093f9570__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_k1332d999__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate"));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_k1332d999() -> Arc<String> { __nm_konst(9827371479542866287u64, "k_strata_kernel_definitions_find_problems_47705862_u_k1332d999", k_strata_kernel_definitions_find_problems_47705862_u_k1332d999__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a__nm_init() -> Arc<String> {
return Arc::new(String::from(": names no error code for more than one match"));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a() -> Arc<String> { __nm_konst(7338684487935377100u64, "k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a", k_strata_kernel_definitions_find_problems_47705862_u_k1d6e7d4a__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00__nm_init() -> Arc<String> {
return Arc::new(String::from(": predicate has "));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00() -> Arc<String> { __nm_konst(13216096652100289882u64, "k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00", k_strata_kernel_definitions_find_problems_47705862_u_ka7210e00__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c() -> Arc<String> { __nm_konst(7426903654318464292u64, "k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c", k_strata_kernel_definitions_find_problems_47705862_u_kd7de6e2c__nm_init) }

fn k_strata_kernel_definitions_find_problems_47705862_u_kff98d394__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_find_problems_47705862_u_kff98d394() -> Arc<Vec<Arc<String>>> { __nm_konst(8113494354326630375u64, "k_strata_kernel_definitions_find_problems_47705862_u_kff98d394", k_strata_kernel_definitions_find_problems_47705862_u_kff98d394__nm_init) }

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_AutomationDef, mut a2: Arc<String>, mut a3: Tstrata_types_AutomationStep, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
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
let mut v_10: Arc<String> = Arc::new(String::new());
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
let mut v_45: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_47: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut x_48: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_56: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_57: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_58: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_72: Arc<Vec<Tstd_Tuple2_f8850f8a>> = Arc::new(Vec::new());
let mut t_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_74: Tstd_Tuple2_f8850f8a = Tstd_Tuple2_f8850f8a::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut t_79: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut t_80: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut t_84: u8 = 0u8;
let mut r_85: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut v_86: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut r_87: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut x_88: Tstd_Option_1c5f5630 = Tstd_Option_1c5f5630::__nm_zero();
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut v_95: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_96: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut x_97: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_98: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_99: u8 = 0u8;
let mut t_100: u8 = 0u8;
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
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut r_115: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut r_123: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_124: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_125: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_127: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_128: u64 = 0u64;
let mut t_129: u64 = 0u64;
let mut t_131: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut r_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_143: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_144: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
v_19 = __f3;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
v_23 = __f3;
v_24 = __f4;
v_25 = __f5;
v_26 = __f6;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_29 = __f0;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_30 = __f0;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
v_35 = __f4;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
v_42 = __f3;
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_144 = a5;
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_47 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_47 = k_std_map_get_086d788b_u(t_46, v_45, v_43.clone());
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
{ let __nm_s = x_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
t_49 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3();
t_50 = __nm_cat(a2, &*{t_49});
t_51 = __nm_cat(t_50, &*{v_43.f_0});
r_143 = { let mut __t = a5; let __v = t_51; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_52 = __f0;
t_53 = v_52.f_3.f_0.clone();
t_54 = ((t_53) ^ (1u8));
t_55 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_56 = v_52.f_3.f_1;
t_57 = a1.f_2.f_0;
t_58 = k_std_set_inter_a80d9909_u(t_55, t_56, t_57);
t_59 = k_std_set_size_906a4d9b(t_58);
t_60 = Big::S(0i64);
t_61 = __nm_beq(t_59, t_60);
t_62 = ((t_54) & (t_61));
if (t_62) != 0 {
t_63 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0();
t_64 = __nm_cat(a2.clone(), &*{t_63});
t_65 = a1.f_0.f_0;
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a();
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = __nm_cat(t_68, &*{v_43.f_0.clone()});
r_70 = { let mut __t = a5; let __v = t_69; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_70 = a5;
}
x_71 = r_70;
t_72 = k_std_map_entries_4149ab7c(v_44.clone());
t_73 = x_71;
t_75 = 0u64;
t_76 = (t_72.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = t_72[__nm_ix(t_75)].clone();
t_78 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf();
t_79 = t_78;
t_81 = 0u64;
t_82 = (v_52.f_2.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = v_52.f_2[__nm_ix(t_81)].clone();
{ let __nm_s = t_79.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1c5f5630::C0 => {
t_84 = __nm_seq(&*{t_80.f_0.clone()}, &*{t_74.f_0.clone()});
if (t_84) != 0 {
r_85 = Tstd_Option_1c5f5630 { v: Arc::new(__nm_Tstd_Option_1c5f5630::C1(t_80)) };
} else {
r_85 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf();
}
r_87 = r_85;
}
__nm_Tstd_Option_1c5f5630::C1(__f0) => {
v_86 = __f0.clone();
r_87 = t_79;
}
_ => {
__nm_trap();
}
}
}
t_79 = r_87;
t_81 = (t_81).wrapping_add(1u64);
}
x_88 = t_79;
{ let __nm_s = x_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1c5f5630::C0 => {
t_89 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5();
t_90 = __nm_cat(a2.clone(), &*{t_89});
t_91 = __nm_cat(t_90, &*{v_43.f_0.clone()});
t_92 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = __nm_cat(t_93, &*{t_74.f_0});
r_124 = { let mut __t = t_73; let __v = t_94; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_1c5f5630::C1(__f0) => {
v_95 = __f0;
t_96 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(a4.clone());
x_97 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(t_74.f_1, t_96);
{ let __nm_s = x_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_98 = __f0;
t_99 = k_strata_kernel_definitions_shape_fits_821e5d4e_u(v_98.clone(), v_95.f_1.clone());
t_100 = ((t_99) ^ (1u8));
if (t_100) != 0 {
t_101 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123();
t_102 = __nm_cat(a2.clone(), &*{t_101});
t_103 = __nm_cat(t_102, &*{t_74.f_0});
t_104 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca();
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = k_strata_kernel_debug_types_Shape_d236c0b5(v_98);
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86();
t_109 = __nm_cat(t_107, &*{t_108});
t_110 = __nm_cat(t_109, &*{v_43.f_0.clone()});
t_111 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = k_strata_kernel_types_FieldType_name_f8696b0f(v_95.f_1);
t_114 = __nm_cat(t_112, &*{t_113});
r_115 = { let mut __t = t_73; let __v = t_114; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_115 = t_73;
}
r_123 = r_115;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_116 = __f0;
t_117 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123();
t_118 = __nm_cat(a2.clone(), &*{t_117});
t_119 = __nm_cat(t_118, &*{t_74.f_0});
t_120 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442();
t_121 = __nm_cat(t_119, &*{t_120});
t_122 = __nm_cat(t_121, &*{v_116});
r_123 = { let mut __t = t_73; let __v = t_122; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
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
t_73 = r_124;
t_75 = (t_75).wrapping_add(1u64);
}
x_125 = t_73;
t_126 = x_125;
t_128 = 0u64;
t_129 = (v_52.f_2.len() as u64);
'l_L_130: loop {
__nm_tick("strata.kernel.definitions.invoke_operation_problems");
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = v_52.f_2[__nm_ix(t_128)].clone();
t_131 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_132 = k_std_map_has_5e05b866_u(t_131, v_44.clone(), t_127.f_0.clone());
t_133 = ((t_132) ^ (1u8));
t_134 = ((t_127.f_2) & (t_133));
if (t_134) != 0 {
t_135 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5();
t_136 = __nm_cat(a2.clone(), &*{t_135});
t_137 = __nm_cat(t_136, &*{v_43.f_0.clone()});
t_138 = k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd();
t_139 = __nm_cat(t_137, &*{t_138});
t_140 = __nm_cat(t_139, &*{t_127.f_0});
r_141 = { let mut __t = t_126; let __v = t_140; __nm_push("strata.kernel.definitions.invoke_operation_problems", &mut __t, __v); __t };
} else {
r_141 = t_126;
}
t_126 = r_141;
t_128 = (t_128).wrapping_add(1u64);
}
x_142 = t_126;
r_143 = x_142;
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

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a__nm_init() -> Arc<String> {
return Arc::new(String::from(" may invoke operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a() -> Arc<String> { __nm_konst(15797378985232590924u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k04148a6a__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca__nm_init() -> Arc<String> {
return Arc::new(String::from(" is "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca() -> Arc<String> { __nm_konst(11923896161752529053u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k34aafcca__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55__nm_init() -> Arc<String> {
return Arc::new(String::from(" expects "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55() -> Arc<String> { __nm_konst(10683350115146116439u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k422e3b55__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442() -> Arc<String> { __nm_konst(12537499811439353434u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k4868a442__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5__nm_init() -> Arc<String> {
return Arc::new(String::from(": operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5() -> Arc<String> { __nm_konst(11339258203453329771u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k5a9031a5__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86__nm_init() -> Arc<String> {
return Arc::new(String::from(", but operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86() -> Arc<String> { __nm_konst(109655458104483313u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k78fdcc86__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd__nm_init() -> Arc<String> {
return Arc::new(String::from(" needs the input "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd() -> Arc<String> { __nm_konst(11443795683372891721u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k7f77a3dd__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf__nm_init() -> Tstd_Option_1c5f5630 {
return Tstd_Option_1c5f5630 { v: Arc::new(__nm_Tstd_Option_1c5f5630::C0) };
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf() -> Tstd_Option_1c5f5630 { __nm_konst(4955314840644685005u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k8c2e8cdf__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0__nm_init() -> Arc<String> {
return Arc::new(String::from(": no run-as role of automation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0() -> Arc<String> { __nm_konst(9083852445042357230u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_k9a597ac0__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123__nm_init() -> Arc<String> {
return Arc::new(String::from(": input "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123() -> Arc<String> { __nm_konst(7972299625918436870u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_kd246e123__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8__nm_init() -> Tstd_Option_113152d7 {
return Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8() -> Tstd_Option_113152d7 { __nm_konst(16993539449119990541u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke4ca54f8__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no input "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f() -> Arc<String> { __nm_konst(6950203507900597249u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke7742c1f__nm_init) }

fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown operation "));
}

pub fn k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3() -> Arc<String> { __nm_konst(7400823455789121175u64, "k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3", k_strata_kernel_definitions_invoke_operati_cc4e1581_u_ke9f179b3__nm_init) }

pub fn k_strata_kernel_definitions_is_param_name_3394175b(mut a0: Arc<String>) -> u8 {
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
let mut v_0: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut r_2: u8 = 0u8;
let mut x_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
r_2 = k_std_map_has_cccebae6_u(t_1, v_0.f_0, a1.clone());
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = ((x_3) ^ (1u8));
if (t_4) != 0 {
t_5 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2();
t_6 = __nm_cat(t_5, &*{a1.f_0});
t_7 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4();
t_8 = __nm_cat(t_6, &*{t_7});
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
} else {
r_9 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f();
}
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(r_9)) };
}

fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2__nm_init() -> Arc<String> {
return Arc::new(String::from("names ledger unit "));
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2() -> Arc<String> { __nm_konst(1061860333686641826u64, "k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2", k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k137a39a2__nm_init) }

fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f() -> Tstd_Option_ac72a09a { __nm_konst(1199864788183555038u64, "k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f", k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_k6c885e9f__nm_init) }

fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not declare"));
}

pub fn k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4() -> Arc<String> { __nm_konst(10457348182637473608u64, "k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4", k_strata_kernel_definitions_ledger_unit_re_0e50094e_u_kfffd46e4__nm_init) }

pub fn k_strata_kernel_definitions_object_fields_e3479ef6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstd_Map_32c06dab) -> Tstd_Tuple2_bec4c5af {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_3: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_3 = Tstd_Tuple2_bec4c5af { f_0: a2, f_1: 0u8 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_2 = __f0;
r_3 = Tstd_Tuple2_bec4c5af { f_0: v_2.f_2, f_1: 1u8 };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e(mut a0: Tstrata_types_TenantOperationDef) -> Tstd_Tuple2_6f51de83 {
let mut t_0: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_2: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_3: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_10: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_11: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_12: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_16: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_17: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_18: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_19: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_23: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_24: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_25: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_28: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_29: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_30: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut v_32: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Arc<String> = Arc::new(String::new());
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Arc<String> = Arc::new(String::new());
let mut v_37: Arc<String> = Arc::new(String::new());
let mut v_38: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_39: Arc<String> = Arc::new(String::new());
let mut v_40: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_41: Arc<String> = Arc::new(String::new());
let mut v_42: Arc<String> = Arc::new(String::new());
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Arc<String> = Arc::new(String::new());
let mut v_45: Arc<String> = Arc::new(String::new());
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut v_49: Arc<String> = Arc::new(String::new());
let mut v_50: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_51: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_52: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_55: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_57: Tstd_Option_28706086 = Tstd_Option_28706086::__nm_zero();
let mut x_58: Tstd_Option_28706086 = Tstd_Option_28706086::__nm_zero();
let mut v_59: Arc<String> = Arc::new(String::new());
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_62: Arc<String> = Arc::new(String::new());
let mut v_63: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_64: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_65: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_66: Arc<String> = Arc::new(String::new());
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_69: Arc<String> = Arc::new(String::new());
let mut v_70: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_71: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_72: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_74: Arc<String> = Arc::new(String::new());
let mut v_75: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_76: Arc<String> = Arc::new(String::new());
let mut v_77: Arc<String> = Arc::new(String::new());
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut v_80: Arc<String> = Arc::new(String::new());
let mut v_81: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_82: Arc<String> = Arc::new(String::new());
let mut v_83: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_84: Arc<String> = Arc::new(String::new());
let mut v_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_87: Arc<String> = Arc::new(String::new());
let mut v_88: Arc<String> = Arc::new(String::new());
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_90: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_91: Arc<String> = Arc::new(String::new());
let mut v_92: Arc<String> = Arc::new(String::new());
let mut v_93: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_94: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_95: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_96: Arc<String> = Arc::new(String::new());
let mut v_97: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_98: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_99: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_100: u8 = 0u8;
let mut x_101: u8 = 0u8;
let mut v_102: Tstd_Tuple2_33a57399 = Tstd_Tuple2_33a57399::__nm_zero();
let mut t_107: Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_33a57399| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>);
let mut t_108: u8 = 0u8;
let mut r_109: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut r_110: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut x_111: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_112: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_113: Arc<String> = Arc::new(String::new());
let mut r_114: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_115: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = k_strata_kernel_definitions_all_steps_a0492d2e(a0.f_6);
t_1 = k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.definitions.operation_powers");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
t_10 = k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3();
t_11 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_8)) };
t_12 = Tstd_Tuple2_33a57399 { f_0: t_10, f_1: t_11 };
r_57 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_12)) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
v_15 = __f2.clone();
v_16 = __f3.clone();
t_17 = k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee();
t_18 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_14)) };
t_19 = Tstd_Tuple2_33a57399 { f_0: t_17, f_1: t_18 };
r_57 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_19)) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
t_23 = k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3();
t_24 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(v_21)) };
t_25 = Tstd_Tuple2_33a57399 { f_0: t_23, f_1: t_24 };
r_57 = Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C1(t_25)) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
v_29 = __f3.clone();
v_30 = __f4.clone();
v_31 = __f5.clone();
v_32 = __f6.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
v_36 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
v_44 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
v_47 = __f2.clone();
v_48 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
v_52 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
v_56 = __f3.clone();
r_57 = k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76();
}
_ => {
__nm_trap();
}
}
}
x_58 = r_57;
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_59 = __f0;
v_60 = __f1;
v_61 = __f2;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_62 = __f0;
v_63 = __f1;
v_64 = __f2;
v_65 = __f3;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_66 = __f0;
v_67 = __f1;
v_68 = __f2;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_69 = __f0;
v_70 = __f1;
v_71 = __f2;
v_72 = __f3;
v_73 = __f4;
v_74 = __f5;
v_75 = __f6;
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_76 = __f0;
v_77 = __f1;
v_78 = __f2;
v_79 = __f3;
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_80 = __f0;
v_81 = __f1;
v_82 = __f2;
v_83 = __f3;
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_84 = __f0;
v_85 = __f1;
v_86 = __f2;
v_87 = __f3;
r_100 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
v_91 = __f3;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_92 = __f0;
v_93 = __f1;
v_94 = __f2;
v_95 = __f3;
r_100 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_96 = __f0;
v_97 = __f1;
v_98 = __f2;
v_99 = __f3;
r_100 = 0u8;
}
_ => {
__nm_trap();
}
}
}
x_101 = r_100;
{ let __nm_s = x_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28706086::C0 => {
r_110 = t_2.f_0;
}
__nm_Tstd_Option_28706086::C1(__f0) => {
v_102 = __f0;
t_107 = { let __c0 = v_102.clone(); (Arc::new(move |_a0: Tstd_Tuple2_33a57399| -> u8 { k_strata_kernel_definitions_operation_powe_04f6f68e_l_103(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_33a57399) -> u8>) };
t_108 = k_std_array_any_91142356_u(t_107, t_2.f_0.clone());
if (t_108) != 0 {
r_109 = t_2.f_0;
} else {
r_109 = { let mut __t = t_2.f_0; let __v = v_102; __nm_push("strata.kernel.definitions.operation_powers", &mut __t, __v); __t };
}
r_110 = r_109;
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
if (x_101) != 0 {
t_112 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_113 = k_strata_kernel_definitions_LEDGER_POST_63c785e9(0u8);
r_114 = k_std_set_insert_9d1a40e7_u(t_112, t_2.f_1, t_113);
} else {
r_114 = t_2.f_1;
}
x_115 = r_114;
t_2 = Tstd_Tuple2_6f51de83 { f_0: x_111, f_1: x_115 };
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76__nm_init() -> Tstd_Option_28706086 {
return Tstd_Option_28706086 { v: Arc::new(__nm_Tstd_Option_28706086::C0) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76() -> Tstd_Option_28706086 { __nm_konst(889901449550667066u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76", k_strata_kernel_definitions_operation_powe_04f6f68e_k04190b76__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C2) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee() -> Tstrata_types_Action { __nm_konst(4585583795523140213u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee", k_strata_kernel_definitions_operation_powe_04f6f68e_k91957dee__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C3) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3() -> Tstrata_types_Action { __nm_konst(4604268476683345642u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3", k_strata_kernel_definitions_operation_powe_04f6f68e_ke10219b3__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6__nm_init() -> Tstd_Tuple2_6f51de83 {
let mut t_0: Arc<Vec<Tstd_Tuple2_33a57399>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = Arc::new(Vec::<Tstd_Tuple2_33a57399>::new());
t_1 = k_std_set_empty_f00da84b();
return Tstd_Tuple2_6f51de83 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6() -> Tstd_Tuple2_6f51de83 { __nm_konst(3441829778685813478u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6", k_strata_kernel_definitions_operation_powe_04f6f68e_ke7e1d1f6__nm_init) }

fn k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C1) };
}

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3() -> Tstrata_types_Action { __nm_konst(1185786886876609344u64, "k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3", k_strata_kernel_definitions_operation_powe_04f6f68e_kf64a7da3__nm_init) }

pub fn k_strata_kernel_definitions_operation_powe_04f6f68e_l_103(mut cp_106: Tstd_Tuple2_33a57399, mut a0: Tstd_Tuple2_33a57399) -> u8 {
let mut t_104: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>> = (Arc::new(|_p0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>);
let mut t_105: Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>> = (Arc::new(|_p0: Tstrata_types_Resource| -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>);
t_104 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> u8> { k_strata_types_Action_eq_8bce0108(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> u8>>) };
t_105 = { (Arc::new(move |_a0: Tstrata_types_Resource| -> Arc<dyn Fn(Tstrata_types_Resource) -> u8> { k_strata_types_Resource_eq_ea274497(_a0) }) as Arc<dyn Fn(Tstrata_types_Resource) -> Arc<dyn Fn(Tstrata_types_Resource) -> u8>>) };
return k_std_Tuple2_eq_7298701e_u(t_104, t_105, a0, cp_106);
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut x_2: Arc<Vec<Tstrata_types_TenantOperationDef>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut x_10: Arc<String> = Arc::new(String::new());
let mut x_11: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Big = Big::default();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_70: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_71: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut x_72: Big = Big::default();
let mut t_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_74: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut v_78: Arc<String> = Arc::new(String::new());
let mut v_79: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_80: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_81: Arc<String> = Arc::new(String::new());
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_84: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_88: Arc<String> = Arc::new(String::new());
let mut v_89: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_90: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_91: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Arc<String> = Arc::new(String::new());
let mut v_94: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_95: Arc<String> = Arc::new(String::new());
let mut v_96: Arc<String> = Arc::new(String::new());
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_98: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut r_154: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_155: Arc<String> = Arc::new(String::new());
let mut v_156: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_157: Arc<String> = Arc::new(String::new());
let mut v_158: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_159: Arc<String> = Arc::new(String::new());
let mut v_160: Arc<String> = Arc::new(String::new());
let mut v_161: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_162: Arc<String> = Arc::new(String::new());
let mut t_207: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>);
let mut t_208: u8 = 0u8;
let mut t_209: u8 = 0u8;
let mut t_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<String> = Arc::new(String::new());
let mut t_212: Arc<String> = Arc::new(String::new());
let mut t_213: Arc<String> = Arc::new(String::new());
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<String> = Arc::new(String::new());
let mut r_218: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_219: Arc<String> = Arc::new(String::new());
let mut v_220: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_221: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_222: Arc<String> = Arc::new(String::new());
let mut v_223: Arc<String> = Arc::new(String::new());
let mut v_224: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_225: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_226: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_227: Arc<String> = Arc::new(String::new());
let mut v_228: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_229: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_230: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_231: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_232: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_233: Big = Big::default();
let mut t_234: u8 = 0u8;
let mut t_235: Arc<String> = Arc::new(String::new());
let mut t_236: Arc<String> = Arc::new(String::new());
let mut t_237: Arc<String> = Arc::new(String::new());
let mut t_238: Arc<String> = Arc::new(String::new());
let mut t_239: Arc<String> = Arc::new(String::new());
let mut t_240: Arc<String> = Arc::new(String::new());
let mut t_241: Big = Big::default();
let mut t_242: Arc<String> = Arc::new(String::new());
let mut t_243: Arc<String> = Arc::new(String::new());
let mut r_244: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_245: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_246: u8 = 0u8;
let mut t_247: u8 = 0u8;
let mut t_248: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_249: Big = Big::default();
let mut t_250: Big = Big::default();
let mut t_251: u8 = 0u8;
let mut t_252: u8 = 0u8;
let mut t_253: Arc<String> = Arc::new(String::new());
let mut t_254: Arc<String> = Arc::new(String::new());
let mut r_255: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_256: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_257: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_258: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_259: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_260: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_261: u64 = 0u64;
let mut t_262: u64 = 0u64;
let mut t_264: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_265: u8 = 0u8;
let mut t_266: u8 = 0u8;
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut r_270: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_271: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_272: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_273: Tstrata_types_TenantOperationInput = Tstrata_types_TenantOperationInput::__nm_zero();
let mut t_274: u64 = 0u64;
let mut t_275: u64 = 0u64;
let mut t_277: u8 = 0u8;
let mut t_278: u8 = 0u8;
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut t_281: Arc<String> = Arc::new(String::new());
let mut t_282: Arc<String> = Arc::new(String::new());
let mut t_283: Arc<String> = Arc::new(String::new());
let mut t_284: Arc<String> = Arc::new(String::new());
let mut r_285: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_286: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_287: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_288: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_289: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_290: u8 = 0u8;
let mut t_291: u8 = 0u8;
let mut t_292: Arc<String> = Arc::new(String::new());
let mut t_293: Arc<String> = Arc::new(String::new());
let mut t_294: Arc<String> = Arc::new(String::new());
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut t_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut r_299: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_300: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_301: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_303: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>);
let mut t_304: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_305: u64 = 0u64;
let mut t_306: u64 = 0u64;
let mut x_308: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_309: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_310: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_311: Arc<String> = Arc::new(String::new());
let mut t_312: u64 = 0u64;
let mut t_313: u64 = 0u64;
let mut t_315: Arc<String> = Arc::new(String::new());
let mut t_316: Arc<String> = Arc::new(String::new());
let mut t_317: Arc<String> = Arc::new(String::new());
let mut t_318: Arc<String> = Arc::new(String::new());
let mut t_319: Arc<String> = Arc::new(String::new());
let mut x_320: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_321: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_323: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_324: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_325: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_326: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_327: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_328: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_329: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_330: u8 = 0u8;
let mut t_331: Arc<String> = Arc::new(String::new());
let mut t_332: Arc<String> = Arc::new(String::new());
let mut t_333: Arc<String> = Arc::new(String::new());
let mut t_334: Arc<String> = Arc::new(String::new());
let mut r_335: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_336: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_348: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>);
let mut t_349: u8 = 0u8;
let mut t_350: u8 = 0u8;
let mut t_351: Arc<String> = Arc::new(String::new());
let mut t_352: Arc<String> = Arc::new(String::new());
let mut t_353: Arc<String> = Arc::new(String::new());
let mut t_354: Arc<String> = Arc::new(String::new());
let mut t_355: Arc<String> = Arc::new(String::new());
let mut t_356: Arc<String> = Arc::new(String::new());
let mut t_357: Arc<String> = Arc::new(String::new());
let mut r_358: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_359: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_360: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_361: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_362: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_363: Arc<String> = Arc::new(String::new());
let mut t_364: Arc<String> = Arc::new(String::new());
let mut t_365: Arc<String> = Arc::new(String::new());
let mut t_366: Arc<String> = Arc::new(String::new());
let mut t_367: Arc<String> = Arc::new(String::new());
let mut t_368: Arc<String> = Arc::new(String::new());
let mut t_369: Arc<String> = Arc::new(String::new());
let mut v_370: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_371: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_372: u8 = 0u8;
let mut t_373: Arc<String> = Arc::new(String::new());
let mut t_374: Arc<String> = Arc::new(String::new());
let mut t_375: Arc<String> = Arc::new(String::new());
let mut t_376: Arc<String> = Arc::new(String::new());
let mut t_377: Arc<String> = Arc::new(String::new());
let mut t_378: Arc<String> = Arc::new(String::new());
let mut t_379: Arc<String> = Arc::new(String::new());
let mut t_380: Arc<String> = Arc::new(String::new());
let mut t_381: Arc<String> = Arc::new(String::new());
let mut r_382: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_383: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_384: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_385: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_386: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut x_387: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut x_388: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_389: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_390: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_391: Tstrata_types_TenantOperationCondition = Tstrata_types_TenantOperationCondition::__nm_zero();
let mut t_392: u64 = 0u64;
let mut t_393: u64 = 0u64;
let mut t_395: Arc<String> = Arc::new(String::new());
let mut x_396: Arc<String> = Arc::new(String::new());
let mut t_397: Arc<String> = Arc::new(String::new());
let mut t_398: Arc<String> = Arc::new(String::new());
let mut t_399: u8 = 0u8;
let mut t_400: Arc<String> = Arc::new(String::new());
let mut t_401: Arc<String> = Arc::new(String::new());
let mut t_402: Arc<String> = Arc::new(String::new());
let mut t_403: Arc<String> = Arc::new(String::new());
let mut t_404: Arc<String> = Arc::new(String::new());
let mut r_405: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_406: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_407: Big = Big::default();
let mut t_408: Big = Big::default();
let mut t_409: u8 = 0u8;
let mut t_410: Arc<String> = Arc::new(String::new());
let mut t_411: Arc<String> = Arc::new(String::new());
let mut t_412: Arc<String> = Arc::new(String::new());
let mut t_413: Arc<String> = Arc::new(String::new());
let mut t_414: Arc<String> = Arc::new(String::new());
let mut t_415: Arc<String> = Arc::new(String::new());
let mut t_416: Arc<String> = Arc::new(String::new());
let mut t_417: Arc<String> = Arc::new(String::new());
let mut t_418: Arc<String> = Arc::new(String::new());
let mut t_419: Big = Big::default();
let mut t_420: Arc<String> = Arc::new(String::new());
let mut t_421: Arc<String> = Arc::new(String::new());
let mut r_422: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_423: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_424: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_425: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_427: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>);
let mut t_428: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_429: u64 = 0u64;
let mut t_430: u64 = 0u64;
let mut x_432: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_433: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_434: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_435: Arc<String> = Arc::new(String::new());
let mut t_436: u64 = 0u64;
let mut t_437: u64 = 0u64;
let mut t_439: Arc<String> = Arc::new(String::new());
let mut t_440: Arc<String> = Arc::new(String::new());
let mut t_441: Arc<String> = Arc::new(String::new());
let mut t_442: Arc<String> = Arc::new(String::new());
let mut t_443: Arc<String> = Arc::new(String::new());
let mut x_444: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_445: Tstrata_kernel_definitions_StepCheck = Tstrata_kernel_definitions_StepCheck::__nm_zero();
let mut t_446: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_447: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut x_448: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_450: Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationStep| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>);
let mut t_451: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_452: u64 = 0u64;
let mut t_453: u64 = 0u64;
let mut x_455: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_456: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_457: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_458: Arc<String> = Arc::new(String::new());
let mut t_459: u64 = 0u64;
let mut t_460: u64 = 0u64;
let mut t_462: Arc<String> = Arc::new(String::new());
let mut t_463: Arc<String> = Arc::new(String::new());
let mut t_464: Arc<String> = Arc::new(String::new());
let mut t_465: Arc<String> = Arc::new(String::new());
let mut t_466: Arc<String> = Arc::new(String::new());
let mut x_467: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_468: Tstd_Tuple2_6f51de83 = Tstd_Tuple2_6f51de83::__nm_zero();
let mut t_469: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_470: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_471: Arc<String> = Arc::new(String::new());
let mut t_472: u64 = 0u64;
let mut t_473: u64 = 0u64;
let mut t_475: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_476: Arc<String> = Arc::new(String::new());
let mut t_477: Arc<String> = Arc::new(String::new());
let mut t_478: Arc<String> = Arc::new(String::new());
let mut t_479: Arc<String> = Arc::new(String::new());
let mut r_480: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_481: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_1 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_0 = __f0.clone();
r_1 = k_std_map_values_bea09c15(v_0);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = a2;
t_5 = 0u64;
t_6 = (x_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = x_2[__nm_ix(t_5)].clone();
t_8 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad();
t_9 = t_4.f_0.f_0.clone();
x_10 = __nm_cat(t_8, &*{t_9});
x_11 = k_strata_kernel_definitions_all_steps_a0492d2e(t_4.f_6.clone());
t_12 = k_strata_kernel_limits_MAX_OPERATION_STEPS_e9265882(0u8);
t_13 = __nm_bofu((((x_11.len() as u64)) as u128));
t_14 = __nm_blt(t_12, t_13);
if (t_14) != 0 {
t_15 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_16 = __nm_cat(x_10.clone(), &*{t_15});
t_17 = __nm_bofu((((x_11.len() as u64)) as u128));
t_18 = __nm_bdec(t_17);
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_limits_MAX_OPERATION_STEPS_e9265882(0u8);
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_21, &*{t_23});
r_25 = { let mut __t = t_3; let __v = t_24; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_25 = t_3;
}
x_26 = r_25;
t_70 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_27(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_71 = k_std_array_filter_9b510815_u(t_70, x_11.clone());
x_72 = __nm_bofu(((({t_71}.len() as u64)) as u128));
t_73 = x_26;
t_75 = 0u64;
t_76 = (x_11.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_11[__nm_ix(t_75)].clone();
{ let __nm_s = t_74;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_78 = __f0;
v_79 = __f1;
v_80 = __f2;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_81 = __f0;
v_82 = __f1;
v_83 = __f2;
v_84 = __f3;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_85 = __f0;
v_86 = __f1;
v_87 = __f2;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_88 = __f0;
v_89 = __f1;
v_90 = __f2;
v_91 = __f3;
v_92 = __f4;
v_93 = __f5;
v_94 = __f6;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_95 = __f0;
v_96 = __f1;
v_97 = __f2;
v_98 = __f3;
t_143 = { let __c0 = v_96.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_99(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_144 = k_std_array_any_ffc70134_u(t_143, x_11.clone());
t_145 = ((t_144) ^ (1u8));
if (t_145) != 0 {
t_146 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8();
t_147 = __nm_cat(x_10.clone(), &*{t_146});
t_148 = __nm_cat(t_147, &*{v_95});
t_149 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a();
t_150 = __nm_cat(t_148, &*{t_149});
t_151 = __nm_cat(t_150, &*{v_96});
t_152 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6();
t_153 = __nm_cat(t_151, &*{t_152});
r_154 = { let mut __t = t_73; let __v = t_153; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_154 = t_73;
}
r_231 = r_154;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_155 = __f0;
v_156 = __f1;
v_157 = __f2;
v_158 = __f3;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_159 = __f0;
v_160 = __f1;
v_161 = __f2;
v_162 = __f3;
t_207 = { let __c0 = v_160.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_163(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> u8>) };
t_208 = k_std_array_any_ffc70134_u(t_207, x_11.clone());
t_209 = ((t_208) ^ (1u8));
if (t_209) != 0 {
t_210 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8();
t_211 = __nm_cat(x_10.clone(), &*{t_210});
t_212 = __nm_cat(t_211, &*{v_159});
t_213 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a();
t_214 = __nm_cat(t_212, &*{t_213});
t_215 = __nm_cat(t_214, &*{v_160});
t_216 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa();
t_217 = __nm_cat(t_215, &*{t_216});
r_218 = { let mut __t = t_73; let __v = t_217; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_218 = t_73;
}
r_231 = r_218;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_219 = __f0;
v_220 = __f1;
v_221 = __f2;
v_222 = __f3;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_223 = __f0;
v_224 = __f1;
v_225 = __f2;
v_226 = __f3;
r_231 = t_73;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_227 = __f0;
v_228 = __f1;
v_229 = __f2;
v_230 = __f3;
r_231 = t_73;
}
_ => {
__nm_trap();
}
}
}
t_73 = r_231;
t_75 = (t_75).wrapping_add(1u64);
}
x_232 = t_73;
t_233 = k_strata_kernel_limits_MAX_OPERATION_POSTI_9cef5e1b(0u8);
t_234 = __nm_blt(t_233, x_72.clone());
if (t_234) != 0 {
t_235 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_236 = __nm_cat(x_10.clone(), &*{t_235});
t_237 = __nm_bdec(x_72);
t_238 = __nm_cat(t_236, &*{t_237});
t_239 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d();
t_240 = __nm_cat(t_238, &*{t_239});
t_241 = k_strata_kernel_limits_MAX_OPERATION_POSTI_9cef5e1b(0u8);
t_242 = __nm_bdec(t_241);
t_243 = __nm_cat(t_240, &*{t_242});
r_244 = { let mut __t = x_232; let __v = t_243; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_244 = x_232;
}
x_245 = r_244;
t_246 = t_4.f_3.f_0.clone();
t_247 = ((t_246) ^ (1u8));
t_248 = t_4.f_3.f_1.clone();
t_249 = k_std_set_size_906a4d9b(t_248);
t_250 = Big::S(0i64);
t_251 = __nm_beq(t_249, t_250);
t_252 = ((t_247) & (t_251));
if (t_252) != 0 {
t_253 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8();
t_254 = __nm_cat(x_10.clone(), &*{t_253});
r_255 = { let mut __t = x_245; let __v = t_254; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_255 = x_245;
}
x_256 = r_255;
t_257 = t_4.f_3.f_1.clone();
t_258 = k_std_set_elements_7ed4fff1(t_257);
t_259 = x_256;
t_261 = 0u64;
t_262 = (t_258.len() as u64);
'l_L_263: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_261) >= (t_262)) as u8)) != 0 {
break 'l_L_263;
} else {
}
t_260 = t_258[__nm_ix(t_261)].clone();
t_264 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_265 = k_std_set_has_4580e789_u(t_264, a1.clone(), t_260.clone());
t_266 = ((t_265) ^ (1u8));
if (t_266) != 0 {
t_267 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf();
t_268 = __nm_cat(x_10.clone(), &*{t_267});
t_269 = __nm_cat(t_268, &*{t_260.f_0});
r_270 = { let mut __t = t_259; let __v = t_269; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_270 = t_259;
}
t_259 = r_270;
t_261 = (t_261).wrapping_add(1u64);
}
x_271 = t_259;
t_272 = x_271;
t_274 = 0u64;
t_275 = (t_4.f_2.len() as u64);
'l_L_276: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_274) >= (t_275)) as u8)) != 0 {
break 'l_L_276;
} else {
}
t_273 = t_4.f_2[__nm_ix(t_274)].clone();
t_277 = k_strata_kernel_definitions_is_param_name_3394175b(t_273.f_0.clone());
t_278 = ((t_277) ^ (1u8));
if (t_278) != 0 {
t_279 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0();
t_280 = __nm_cat(x_10.clone(), &*{t_279});
t_281 = k_strata_kernel_debug_str_366768f8(t_273.f_0.clone());
t_282 = __nm_cat(t_280, &*{t_281});
t_283 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0();
t_284 = __nm_cat(t_282, &*{t_283});
r_285 = { let mut __t = t_272; let __v = t_284; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_285 = t_272;
}
x_286 = r_285;
t_287 = k_strata_kernel_types_FieldType_ref_target_01044950(t_273.f_1);
{ let __nm_s = t_287;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_300 = x_286;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_288 = __f0;
t_289 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_290 = k_std_map_has_603daa88_u(t_289, a0.f_1.clone(), v_288.f_0.clone());
t_291 = ((t_290) ^ (1u8));
if (t_291) != 0 {
t_292 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0();
t_293 = __nm_cat(x_10.clone(), &*{t_292});
t_294 = __nm_cat(t_293, &*{t_273.f_0});
t_295 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea();
t_296 = __nm_cat(t_294, &*{t_295});
t_297 = v_288.f_0.f_0;
t_298 = __nm_cat(t_296, &*{t_297});
r_299 = { let mut __t = x_286; let __v = t_298; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_299 = x_286;
}
r_300 = r_299;
}
_ => {
__nm_trap();
}
}
}
t_272 = r_300;
t_274 = (t_274).wrapping_add(1u64);
}
x_301 = t_272;
t_303 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<String> { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_302(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>) };
t_304 = Arc::new(Vec::<Arc<String>>::new());
t_305 = 0u64;
t_306 = (t_4.f_2.len() as u64);
'l_L_307: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_305) >= (t_306)) as u8)) != 0 {
break 'l_L_307;
} else {
}
{ let __v = (&*(t_303.clone()))(t_4.f_2[__nm_ix(t_305)].clone()); __nm_push("strata.kernel.definitions.operation_problems", &mut t_304, __v); }
t_305 = (t_305).wrapping_add(1u64);
}
x_308 = t_304;
t_309 = k_strata_kernel_definitions_repeated_65409d39(x_308.clone());
t_310 = x_301;
t_312 = 0u64;
t_313 = (t_309.len() as u64);
'l_L_314: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_312) >= (t_313)) as u8)) != 0 {
break 'l_L_314;
} else {
}
t_311 = t_309[__nm_ix(t_312)].clone();
t_315 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0();
t_316 = __nm_cat(x_10.clone(), &*{t_315});
t_317 = __nm_cat(t_316, &*{t_311});
t_318 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9();
t_319 = __nm_cat(t_317, &*{t_318});
{ let __v = t_319; __nm_push("strata.kernel.definitions.operation_problems", &mut t_310, __v); }
t_312 = (t_312).wrapping_add(1u64);
}
x_320 = t_310;
t_321 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_323 = { (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_322(_a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_324 = k_std_array_filter_f106dbf4_u(t_323, x_308);
x_325 = k_std_set_of_array_7ceb5b19_u(t_321, t_324);
{ let __nm_s = t_4.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_36a743c9::C0 => {
t_326 = k_std_map_empty_709d5aea();
r_386 = Tstd_Tuple2_4f77ba47 { f_0: t_326, f_1: x_320 };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_327 = __f0.clone();
t_328 = k_std_map_empty_709d5aea();
x_329 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_327.f_0.clone(), t_328);
t_330 = ((x_329.f_1) ^ (1u8));
if (t_330) != 0 {
t_331 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df();
t_332 = __nm_cat(x_10.clone(), &*{t_331});
t_333 = v_327.f_0.f_0.clone();
t_334 = __nm_cat(t_332, &*{t_333});
r_335 = { let mut __t = x_320; let __v = t_334; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_335 = x_320;
}
x_336 = r_335;
t_348 = { let __c0 = v_327.f_1.clone(); let __c1 = v_327.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> u8 { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_337(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> u8>) };
t_349 = k_std_array_any_294fa619_u(t_348, t_4.f_2.clone());
t_350 = ((t_349) ^ (1u8));
if (t_350) != 0 {
t_351 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f();
t_352 = __nm_cat(x_10.clone(), &*{t_351});
t_353 = __nm_cat(t_352, &*{v_327.f_1});
t_354 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847();
t_355 = __nm_cat(t_353, &*{t_354});
t_356 = v_327.f_0.f_0.clone();
t_357 = __nm_cat(t_355, &*{t_356});
r_358 = { let mut __t = x_336; let __v = t_357; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_358 = x_336;
}
x_359 = r_358;
{ let __nm_s = v_327.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_384 = x_359;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_360 = __f0;
t_361 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_362 = k_std_map_get_57f6cd71_u(t_361, x_329.f_0.clone(), v_360.clone());
{ let __nm_s = t_362;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_363 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9();
t_364 = __nm_cat(x_10.clone(), &*{t_363});
t_365 = __nm_cat(t_364, &*{v_360.f_0});
t_366 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a();
t_367 = __nm_cat(t_365, &*{t_366});
t_368 = v_327.f_0.f_0;
t_369 = __nm_cat(t_367, &*{t_368});
r_383 = { let mut __t = x_359; let __v = t_369; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_370 = __f0;
t_371 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378();
t_372 = k_strata_types_FieldType_eq_ed28b960_u(v_370.f_2, t_371);
if (t_372) != 0 {
r_382 = x_359;
} else {
t_373 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9();
t_374 = __nm_cat(x_10.clone(), &*{t_373});
t_375 = __nm_cat(t_374, &*{v_360.f_0});
t_376 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831();
t_377 = __nm_cat(t_375, &*{t_376});
t_378 = v_327.f_0.f_0;
t_379 = __nm_cat(t_377, &*{t_378});
t_380 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55();
t_381 = __nm_cat(t_379, &*{t_380});
r_382 = { let mut __t = x_359; let __v = t_381; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
r_383 = r_382;
}
_ => {
__nm_trap();
}
}
}
r_384 = r_383;
}
_ => {
__nm_trap();
}
}
}
x_385 = r_384;
r_386 = Tstd_Tuple2_4f77ba47 { f_0: x_329.f_0, f_1: x_385 };
}
_ => {
__nm_trap();
}
}
}
x_387 = r_386;
x_388 = x_387.f_0;
x_389 = x_387.f_1;
t_390 = x_389;
t_392 = 0u64;
t_393 = (t_4.f_5.len() as u64);
'l_L_394: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_392) >= (t_393)) as u8)) != 0 {
break 'l_L_394;
} else {
}
t_391 = t_4.f_5[__nm_ix(t_392)].clone();
t_395 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc();
x_396 = __nm_cat(t_395, &*{t_391.f_0});
t_397 = k_std_str_trim_f3b21b62(t_391.f_2);
t_398 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1();
t_399 = __nm_seq(&*{t_397}, &*{t_398});
if (t_399) != 0 {
t_400 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_401 = __nm_cat(x_10.clone(), &*{t_400});
t_402 = __nm_cat(t_401, &*{x_396.clone()});
t_403 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e();
t_404 = __nm_cat(t_402, &*{t_403});
r_405 = { let mut __t = t_390; let __v = t_404; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_405 = t_390;
}
x_406 = r_405;
x_407 = k_strata_kernel_definitions_expr_nodes_9ca76adc(t_391.f_1.clone());
t_408 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_409 = __nm_blt(t_408, x_407.clone());
if (t_409) != 0 {
t_410 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_411 = __nm_cat(x_10.clone(), &*{t_410});
t_412 = __nm_cat(t_411, &*{x_396.clone()});
t_413 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a();
t_414 = __nm_cat(t_412, &*{t_413});
t_415 = __nm_bdec(x_407);
t_416 = __nm_cat(t_414, &*{t_415});
t_417 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48();
t_418 = __nm_cat(t_416, &*{t_417});
t_419 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_420 = __nm_bdec(t_419);
t_421 = __nm_cat(t_418, &*{t_420});
r_422 = { let mut __t = x_406; let __v = t_421; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
} else {
r_422 = x_406;
}
x_423 = r_422;
t_424 = Tstrata_kernel_expr_TypeEnv { f_0: x_388.clone(), f_1: x_325.clone(), f_2: a1.clone(), f_3: a0.f_1.clone() };
t_390 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_423, x_10.clone(), x_396, t_391.f_1, t_424, 1u8);
t_392 = (t_392).wrapping_add(1u64);
}
x_425 = t_390;
t_427 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> Arc<String> { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_426(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> Arc<String>>) };
t_428 = Arc::new(Vec::<Arc<String>>::new());
t_429 = 0u64;
t_430 = (t_4.f_5.len() as u64);
'l_L_431: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_429) >= (t_430)) as u8)) != 0 {
break 'l_L_431;
} else {
}
{ let __v = (&*(t_427.clone()))(t_4.f_5[__nm_ix(t_429)].clone()); __nm_push("strata.kernel.definitions.operation_problems", &mut t_428, __v); }
t_429 = (t_429).wrapping_add(1u64);
}
x_432 = t_428;
t_433 = k_strata_kernel_definitions_repeated_65409d39(x_432);
t_434 = x_425;
t_436 = 0u64;
t_437 = (t_433.len() as u64);
'l_L_438: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_436) >= (t_437)) as u8)) != 0 {
break 'l_L_438;
} else {
}
t_435 = t_433[__nm_ix(t_436)].clone();
t_439 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3();
t_440 = __nm_cat(x_10.clone(), &*{t_439});
t_441 = __nm_cat(t_440, &*{t_435});
t_442 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9();
t_443 = __nm_cat(t_441, &*{t_442});
{ let __v = t_443; __nm_push("strata.kernel.definitions.operation_problems", &mut t_434, __v); }
t_436 = (t_436).wrapping_add(1u64);
}
x_444 = t_434;
t_445 = Tstrata_kernel_definitions_StepCheck { f_0: a0.clone(), f_1: a1.clone(), f_2: x_388, f_3: x_10.clone(), f_4: x_325.clone() };
t_446 = k_std_set_empty_f00da84b();
t_447 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(t_445, t_4.f_6.clone(), x_325, t_446, x_444);
x_448 = t_447.f_2;
t_450 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationStep| -> Arc<String> { k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_449(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationStep) -> Arc<String>>) };
t_451 = Arc::new(Vec::<Arc<String>>::new());
t_452 = 0u64;
t_453 = (x_11.len() as u64);
'l_L_454: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_452) >= (t_453)) as u8)) != 0 {
break 'l_L_454;
} else {
}
{ let __v = (&*(t_450.clone()))(x_11[__nm_ix(t_452)].clone()); __nm_push("strata.kernel.definitions.operation_problems", &mut t_451, __v); }
t_452 = (t_452).wrapping_add(1u64);
}
x_455 = t_451;
t_456 = k_strata_kernel_definitions_repeated_65409d39(x_455);
t_457 = x_448;
t_459 = 0u64;
t_460 = (t_456.len() as u64);
'l_L_461: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_459) >= (t_460)) as u8)) != 0 {
break 'l_L_461;
} else {
}
t_458 = t_456[__nm_ix(t_459)].clone();
t_462 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f();
t_463 = __nm_cat(x_10.clone(), &*{t_462});
t_464 = __nm_cat(t_463, &*{t_458});
t_465 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9();
t_466 = __nm_cat(t_464, &*{t_465});
{ let __v = t_466; __nm_push("strata.kernel.definitions.operation_problems", &mut t_457, __v); }
t_459 = (t_459).wrapping_add(1u64);
}
x_467 = t_457;
t_468 = k_strata_kernel_definitions_operation_powe_04f6f68e(t_4);
t_469 = k_std_set_elements_d9bfcab4(t_468.f_1);
t_470 = x_467;
t_472 = 0u64;
t_473 = (t_469.len() as u64);
'l_L_474: loop {
__nm_tick("strata.kernel.definitions.operation_problems");
if ((((t_472) >= (t_473)) as u8)) != 0 {
break 'l_L_474;
} else {
}
t_471 = t_469[__nm_ix(t_472)].clone();
t_475 = k_strata_kernel_definitions_capability_ref_7266ebaf_u(a0.clone(), t_471);
{ let __nm_s = t_475;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_480 = t_470;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_476 = __f0;
t_477 = k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a();
t_478 = __nm_cat(x_10.clone(), &*{t_477});
t_479 = __nm_cat(t_478, &*{v_476});
r_480 = { let mut __t = t_470; let __v = t_479; __nm_push("strata.kernel.definitions.operation_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_470 = r_480;
t_472 = (t_472).wrapping_add(1u64);
}
x_481 = t_470;
t_3 = x_481;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831() -> Arc<String> { __nm_konst(5915381571360711935u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k04fa2831__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326__nm_init() -> Arc<Vec<Tstrata_types_TenantOperationDef>> {
return Arc::new(Vec::<Tstrata_types_TenantOperationDef>::new());
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326() -> Arc<Vec<Tstrata_types_TenantOperationDef>> { __nm_konst(9025380344401379856u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k0bfd7326__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc__nm_init() -> Arc<String> {
return Arc::new(String::from("condition "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc() -> Arc<String> { __nm_konst(7607580132909347157u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k12c4b1bc__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is no post-ledger-transaction step of the operation"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa() -> Arc<String> { __nm_konst(16407654519802915093u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k1972efaa__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8__nm_init() -> Arc<String> {
return Arc::new(String::from(": names no invoker"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8() -> Arc<String> { __nm_konst(6224781042511405048u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k2711f1d8__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf() -> Arc<String> { __nm_konst(12838654333037708112u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28497bdf__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a__nm_init() -> Arc<String> {
return Arc::new(String::from(": reverses "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a() -> Arc<String> { __nm_konst(16108365096464005602u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k28ede48a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a() -> Arc<String> { __nm_konst(2389770957968330135u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k351cd20a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e__nm_init() -> Arc<String> {
return Arc::new(String::from(" names no error code"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e() -> Arc<String> { __nm_konst(10590038044902001965u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k36b0888e__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0__nm_init() -> Arc<String> {
return Arc::new(String::from(": input "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0() -> Arc<String> { __nm_konst(13347287853941835080u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3b4533e0__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown subject object type "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df() -> Arc<String> { __nm_konst(15587751877423475614u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k3ea811df__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3__nm_init() -> Arc<String> {
return Arc::new(String::from(": condition "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3() -> Arc<String> { __nm_konst(9275046611032541334u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k405bb5d3__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9__nm_init() -> Arc<String> {
return Arc::new(String::from(" is declared twice"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9() -> Arc<String> { __nm_konst(3247589750317187208u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4511b4c9__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad__nm_init() -> Arc<String> {
return Arc::new(String::from("operation "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad() -> Arc<String> { __nm_konst(5886505905249414316u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k487c22ad__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1() -> Arc<String> { __nm_konst(3833593636773770522u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4a3bf9d1__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not text"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55() -> Arc<String> { __nm_konst(3325155613053885481u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k4e6f2d55__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a() -> Arc<String> { __nm_konst(11871431637798755087u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k590b264a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is no posting step of the operation"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6() -> Arc<String> { __nm_konst(5998789712097856118u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k668fa4d6__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea__nm_init() -> Arc<String> {
return Arc::new(String::from(" refers to unknown object type "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea() -> Arc<String> { __nm_konst(3696333719300092043u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k67c9a6ea__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378() -> Tstrata_types_FieldType { __nm_konst(1554760229663663497u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k70c26378__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f__nm_init() -> Arc<String> {
return Arc::new(String::from(": subject input "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f() -> Arc<String> { __nm_konst(10952420000210934806u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k71e5771f__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f__nm_init() -> Arc<String> {
return Arc::new(String::from(": step "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f() -> Arc<String> { __nm_konst(11735334355264138044u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k7921fe7f__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference to "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847() -> Arc<String> { __nm_konst(3964839490405086254u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847", k_strata_kernel_definitions_operation_prob_0777cbb4_u_k91fc8847__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328__nm_init() -> Arc<String> {
return Arc::new(String::from(" steps is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328() -> Arc<String> { __nm_konst(17731557657823898800u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328", k_strata_kernel_definitions_operation_prob_0777cbb4_u_ka72e3328__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a name"));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0() -> Arc<String> { __nm_konst(7707690949511370022u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb05eb4c0__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9__nm_init() -> Arc<String> {
return Arc::new(String::from(": self-action field "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9() -> Arc<String> { __nm_konst(7520370434821467893u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kb715ebf9__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes, more than the maximum of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48() -> Arc<String> { __nm_konst(1296143545298966965u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kbbd6ef48__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8() -> Arc<String> { __nm_konst(14331390266628137804u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8", k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke076ccf8__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a() -> Arc<String> { __nm_konst(3660564936701641356u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a", k_strata_kernel_definitions_operation_prob_0777cbb4_u_ke302945a__nm_init) }

fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d__nm_init() -> Arc<String> {
return Arc::new(String::from(" posting steps is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d() -> Arc<String> { __nm_konst(9794300830598419223u64, "k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d", k_strata_kernel_definitions_operation_prob_0777cbb4_u_kf4a36f3d__nm_init) }

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_163(mut cp_189: Arc<String>, mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_164: Arc<String> = Arc::new(String::new());
let mut v_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_166: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_167: Arc<String> = Arc::new(String::new());
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_170: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_171: Arc<String> = Arc::new(String::new());
let mut v_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_173: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_174: Arc<String> = Arc::new(String::new());
let mut v_175: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_176: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_177: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_178: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_179: Arc<String> = Arc::new(String::new());
let mut v_180: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_181: Arc<String> = Arc::new(String::new());
let mut v_182: Arc<String> = Arc::new(String::new());
let mut v_183: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_184: Arc<String> = Arc::new(String::new());
let mut v_185: Arc<String> = Arc::new(String::new());
let mut v_186: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_187: Arc<String> = Arc::new(String::new());
let mut v_188: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_190: Arc<String> = Arc::new(String::new());
let mut v_191: Arc<String> = Arc::new(String::new());
let mut v_192: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_193: Arc<String> = Arc::new(String::new());
let mut v_194: Arc<String> = Arc::new(String::new());
let mut v_195: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_196: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_197: Arc<String> = Arc::new(String::new());
let mut v_198: Arc<String> = Arc::new(String::new());
let mut v_199: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_200: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_201: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_202: Arc<String> = Arc::new(String::new());
let mut v_203: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_204: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_205: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_206: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_164 = __f0;
v_165 = __f1;
v_166 = __f2;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_167 = __f0;
v_168 = __f1;
v_169 = __f2;
v_170 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_171 = __f0;
v_172 = __f1;
v_173 = __f2;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_174 = __f0;
v_175 = __f1;
v_176 = __f2;
v_177 = __f3;
v_178 = __f4;
v_179 = __f5;
v_180 = __f6;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_181 = __f0;
v_182 = __f1;
v_183 = __f2;
v_184 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_185 = __f0;
v_186 = __f1;
v_187 = __f2;
v_188 = __f3;
r_206 = __nm_seq(&*{v_185}, &*{cp_189});
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_190 = __f0;
v_191 = __f1;
v_192 = __f2;
v_193 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_194 = __f0;
v_195 = __f1;
v_196 = __f2;
v_197 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_198 = __f0;
v_199 = __f1;
v_200 = __f2;
v_201 = __f3;
r_206 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_202 = __f0;
v_203 = __f1;
v_204 = __f2;
v_205 = __f3;
r_206 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_206;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_27(mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_35: Arc<String> = Arc::new(String::new());
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Arc<String> = Arc::new(String::new());
let mut v_39: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_40: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_41: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Arc<String> = Arc::new(String::new());
let mut v_44: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_45: Arc<String> = Arc::new(String::new());
let mut v_46: Arc<String> = Arc::new(String::new());
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut v_49: Arc<String> = Arc::new(String::new());
let mut v_50: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_53: Arc<String> = Arc::new(String::new());
let mut v_54: Arc<String> = Arc::new(String::new());
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut v_57: Arc<String> = Arc::new(String::new());
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_60: Arc<String> = Arc::new(String::new());
let mut v_61: Arc<String> = Arc::new(String::new());
let mut v_62: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_63: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_64: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_67: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_69: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_28 = __f0;
v_29 = __f1;
v_30 = __f2;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_35 = __f0;
v_36 = __f1;
v_37 = __f2;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
v_41 = __f3;
v_42 = __f4;
v_43 = __f5;
v_44 = __f6;
r_69 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_45 = __f0;
v_46 = __f1;
v_47 = __f2;
v_48 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
v_52 = __f3;
r_69 = 1u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_53 = __f0;
v_54 = __f1;
v_55 = __f2;
v_56 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_57 = __f0;
v_58 = __f1;
v_59 = __f2;
v_60 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_61 = __f0;
v_62 = __f1;
v_63 = __f2;
v_64 = __f3;
r_69 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
v_68 = __f3;
r_69 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_69;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_302(mut a0: Tstrata_types_TenantOperationInput) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_322(mut a0: Arc<String>) -> u8 {
return k_strata_kernel_definitions_is_param_name_3394175b(a0);
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_337(mut cp_338: Arc<String>, mut cp_342: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_TenantOperationInput) -> u8 {
let mut t_339: u8 = 0u8;
let mut v_340: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_341: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_343: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_344: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_345: u64 = 0u64;
let mut v_346: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_347: u8 = 0u8;
t_339 = __nm_seq(&*{a0.f_0}, &*{cp_338});
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_340 = __f0;
v_341 = __f1;
r_347 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_340, cp_342);
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_343 = __f0;
r_347 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_344 = __f0;
v_345 = __f1;
v_346 = __f2;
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
return ((t_339) & (r_347));
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_426(mut a0: Tstrata_types_TenantOperationCondition) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_449(mut a0: Tstrata_types_TenantOperationStep) -> Arc<String> {
return k_strata_kernel_definitions_step_id_65e9c68b(a0);
}

pub fn k_strata_kernel_definitions_operation_prob_0777cbb4_u_l_99(mut cp_117: Arc<String>, mut a0: Tstrata_types_TenantOperationStep) -> u8 {
let mut v_100: Arc<String> = Arc::new(String::new());
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_102: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_103: Arc<String> = Arc::new(String::new());
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_106: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_107: Arc<String> = Arc::new(String::new());
let mut v_108: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Arc<String> = Arc::new(String::new());
let mut v_111: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_112: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_113: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Arc<String> = Arc::new(String::new());
let mut v_116: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_118: Arc<String> = Arc::new(String::new());
let mut v_119: Arc<String> = Arc::new(String::new());
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_121: Arc<String> = Arc::new(String::new());
let mut v_122: Arc<String> = Arc::new(String::new());
let mut v_123: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_124: Arc<String> = Arc::new(String::new());
let mut v_125: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_126: Arc<String> = Arc::new(String::new());
let mut v_127: Arc<String> = Arc::new(String::new());
let mut v_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_129: Arc<String> = Arc::new(String::new());
let mut v_130: Arc<String> = Arc::new(String::new());
let mut v_131: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_133: Arc<String> = Arc::new(String::new());
let mut v_134: Arc<String> = Arc::new(String::new());
let mut v_135: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_136: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_137: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_138: Arc<String> = Arc::new(String::new());
let mut v_139: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_140: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_141: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_142: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_100 = __f0;
v_101 = __f1;
v_102 = __f2;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_103 = __f0;
v_104 = __f1;
v_105 = __f2;
v_106 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_107 = __f0;
v_108 = __f1;
v_109 = __f2;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_110 = __f0;
v_111 = __f1;
v_112 = __f2;
v_113 = __f3;
v_114 = __f4;
v_115 = __f5;
v_116 = __f6;
r_142 = __nm_seq(&*{v_110}, &*{cp_117});
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_118 = __f0;
v_119 = __f1;
v_120 = __f2;
v_121 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_122 = __f0;
v_123 = __f1;
v_124 = __f2;
v_125 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_126 = __f0;
v_127 = __f1;
v_128 = __f2;
v_129 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_130 = __f0;
v_131 = __f1;
v_132 = __f2;
v_133 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_134 = __f0;
v_135 = __f1;
v_136 = __f2;
v_137 = __f3;
r_142 = 0u8;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_138 = __f0;
v_139 = __f1;
v_140 = __f2;
v_141 = __f3;
r_142 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_142;
}

pub fn k_strata_kernel_definitions_reachable_57415fd5(mut a0: Tstrata_types_AutomationDef) -> Tstd_Set_1f9950f9 {
let mut t_0: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_3: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut r_4: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut x_5: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_11: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_12: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_18: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_19: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_24: Tstd_Option_f1785a97 = Tstd_Option_f1785a97::__nm_zero();
let mut v_25: Tstrata_types_AutomationStepDef = Tstrata_types_AutomationStepDef::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_27: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_28: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut t_33: u8 = 0u8;
let mut t_34: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
let mut r_35: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut r_36: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut x_37: Tstd_Set_1f9950f9 = Tstd_Set_1f9950f9::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>);
t_0 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_1 = k_std_map_has_03842140_u(t_0, a0.f_5.clone(), a0.f_4.clone());
if (t_1) != 0 {
t_2 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_3 = k_std_set_empty_fc792955();
r_4 = k_std_set_insert_e9a3b042_u(t_2, t_3, a0.f_4);
} else {
r_4 = k_std_set_empty_fc792955();
}
x_5 = r_4;
t_6 = Big::S(0i64);
t_7 = k_std_map_size_a1607198(a0.f_5.clone());
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_7, t_8);
t_10 = k_std_array_range_b5e8a0dd_u(t_6, t_9);
t_11 = k_std_set_empty_fc792955();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.definitions.reachable");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
t_17 = k_std_set_elements_5042d8cf(t_12.clone());
t_18 = x_5.clone();
t_20 = 0u64;
t_21 = (t_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.definitions.reachable");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_17[__nm_ix(t_20)].clone();
t_23 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_24 = k_std_map_get_23246807_u(t_23, a0.f_5.clone(), t_19);
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1785a97::C0 => {
r_36 = t_18;
}
__nm_Tstd_Option_f1785a97::C1(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_definitions_successors_6c8b892d(v_25);
t_27 = t_18;
t_29 = 0u64;
t_30 = (t_26.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.definitions.reachable");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_26[__nm_ix(t_29)].clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_33 = k_std_map_has_03842140_u(t_32, a0.f_5.clone(), t_28.clone());
if (t_33) != 0 {
t_34 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
r_35 = k_std_set_insert_e9a3b042_u(t_34, t_27, t_28);
} else {
r_35 = t_27;
}
t_27 = r_35;
t_29 = (t_29).wrapping_add(1u64);
}
r_36 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_18 = r_36;
t_20 = (t_20).wrapping_add(1u64);
}
x_37 = t_18;
t_38 = { (Arc::new(move |_a0: Tstrata_types_StepName| -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering> { k_strata_types_StepName_cmp_44501c21(_a0) }) as Arc<dyn Fn(Tstrata_types_StepName) -> Arc<dyn Fn(Tstrata_types_StepName) -> Tstd_Ordering>>) };
t_12 = k_std_set_union_e15d46f0_u(t_38, t_12, x_37);
t_14 = (t_14).wrapping_add(1u64);
}
return t_12;
}

pub fn k_strata_kernel_definitions_repeated_65409d39(mut a0: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_14: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut r_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_definitions_repeated_65409d39_k56ce12d8();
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
t_8 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_definitions_repeated_65409d39_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_9 = k_std_array_any_2cbde623_u(t_8, t_1.clone());
t_10 = ((t_9) ^ (1u8));
t_11 = Big::S(1i64);
t_14 = { let __c0 = t_2.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_definitions_repeated_65409d39_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_15 = k_std_array_filter_f106dbf4_u(t_14, a0.clone());
t_16 = __nm_bofu(((({t_15}.len() as u64)) as u128));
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

fn k_strata_kernel_definitions_repeated_65409d39_k56ce12d8__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_repeated_65409d39_k56ce12d8() -> Arc<Vec<Arc<String>>> { __nm_konst(7314651799681926310u64, "k_strata_kernel_definitions_repeated_65409d39_k56ce12d8", k_strata_kernel_definitions_repeated_65409d39_k56ce12d8__nm_init) }

pub fn k_strata_kernel_definitions_repeated_65409d39_l_12(mut cp_13: Arc<String>, mut a0: Arc<String>) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0, cp_13);
}

pub fn k_strata_kernel_definitions_repeated_65409d39_l_6(mut cp_7: Arc<String>, mut a0: Arc<String>) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0, cp_7);
}

pub fn k_strata_kernel_definitions_report_85b650e6_u(mut a0: Tstrata_kernel_definitions_ReferenceCheck, mut a1: Arc<String>, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut r_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(__f0) => {
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = a2;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0();
t_3 = __nm_cat(a1, &*{t_2});
t_4 = __nm_cat(t_3, &*{v_1});
r_5 = { let mut __t = a2; let __v = t_4; __nm_push("strata.kernel.definitions.report", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
__nm_Tstrata_kernel_definitions_ReferenceCheck::C1 => {
r_6 = a2;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0() -> Arc<String> { __nm_konst(11371427359922502659u64, "k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0", k_strata_kernel_definitions_report_85b650e6_u_ke3fb3ad0__nm_init) }

pub fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ScheduleId) -> Tstrata_kernel_definitions_ReferenceCheck {
return k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9();
}

fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9__nm_init() -> Tstrata_kernel_definitions_ReferenceCheck {
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C1) };
}

pub fn k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9() -> Tstrata_kernel_definitions_ReferenceCheck { __nm_konst(2773955724745355383u64, "k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9", k_strata_kernel_definitions_schedule_refer_46dec1a6_u_k31bcbef9__nm_init) }

pub fn k_strata_kernel_definitions_segment_refere_274e1197_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SegmentId) -> Tstrata_kernel_definitions_ReferenceCheck {
return k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2();
}

fn k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2__nm_init() -> Tstrata_kernel_definitions_ReferenceCheck {
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C1) };
}

pub fn k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2() -> Tstrata_kernel_definitions_ReferenceCheck { __nm_konst(16493517209121257318u64, "k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2", k_strata_kernel_definitions_segment_refere_274e1197_u_kec123bc2__nm_init) }

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_ac72a09a {
let mut x_0: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut x_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_3: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_8: u8 = 0u8;
let mut x_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = k_strata_kernel_settings_definition_4873b07d_u(a0, a1.clone());
x_1 = a1.f_0;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_2 = __f0;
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
t_6 = { let __c0 = x_1.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_definitions_setting_refere_52ff3485_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_7 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(0u8);
r_8 = k_std_array_any_2cbde623_u(t_6, t_7);
}
x_9 = r_8;
t_10 = ((x_9) ^ (1u8));
if (t_10) != 0 {
t_11 = k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe();
t_12 = __nm_cat(t_11, &*{x_1});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
} else {
r_13 = k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548();
}
return r_13;
}

fn k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548() -> Tstd_Option_ac72a09a { __nm_konst(8258230431863683952u64, "k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548", k_strata_kernel_definitions_setting_refere_52ff3485_u_kd66f2548__nm_init) }

fn k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown setting "));
}

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe() -> Arc<String> { __nm_konst(9967284215009588722u64, "k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe", k_strata_kernel_definitions_setting_refere_52ff3485_u_ke22ebdbe__nm_init) }

pub fn k_strata_kernel_definitions_setting_refere_52ff3485_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> u8 {
return __nm_seq(&*{a0}, &*{cp_5});
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_SettingId, mut a3: Tstrata_types_OperationSettingLevel, mut a4: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_7: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut r_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_settings_definition_4873b07d_u(a0, a2.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
t_1 = k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61();
t_2 = k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2();
t_3 = __nm_cat(a2.f_0, &*{t_2});
t_4 = __nm_cat(t_1, &*{t_3});
t_5 = __nm_cat(a1, &*{t_4});
r_20 = { let mut __t = a4; let __v = t_5; __nm_push("strata.kernel.definitions.setting_write_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_7 = k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_7 = k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97();
}
_ => {
__nm_trap();
}
}
}
t_8 = k_strata_kernel_settings_is_open_4b796051_u(v_6, r_7);
t_9 = ((t_8) ^ (1u8));
if (t_9) != 0 {
t_10 = k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61();
t_11 = k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd();
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_OperationSettingLevel::C0 => {
r_12 = k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df();
}
__nm_Tstrata_types_OperationSettingLevel::C1 => {
r_12 = k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840();
}
_ => {
__nm_trap();
}
}
}
t_13 = k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28();
t_14 = __nm_cat(r_12, &*{t_13});
t_15 = __nm_cat(t_11, &*{t_14});
t_16 = __nm_cat(a2.f_0, &*{t_15});
t_17 = __nm_cat(t_10, &*{t_16});
t_18 = __nm_cat(a1, &*{t_17});
r_19 = { let mut __t = a4; let __v = t_18; __nm_push("strata.kernel.definitions.setting_write_problems", &mut __t, __v); __t };
} else {
r_19 = a4;
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e() -> Tstrata_types_SettingLevel { __nm_konst(1463744084179280477u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e", k_strata_kernel_definitions_setting_write__5434f66c_u_k0558d04e__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df() -> Arc<String> { __nm_konst(18220576932030024541u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df", k_strata_kernel_definitions_setting_write__5434f66c_u_k09e178df__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2() -> Arc<String> { __nm_konst(12048874765445308392u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2", k_strata_kernel_definitions_setting_write__5434f66c_u_k29a51eb2__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97() -> Tstrata_types_SettingLevel { __nm_konst(12931440277701186595u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97", k_strata_kernel_definitions_setting_write__5434f66c_u_k5ce87a97__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant"));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840() -> Arc<String> { __nm_konst(13560730359929096221u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840", k_strata_kernel_definitions_setting_write__5434f66c_u_k7f14a840__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61__nm_init() -> Arc<String> {
return Arc::new(String::from(": writes "));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61() -> Arc<String> { __nm_konst(9344497102955756956u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61", k_strata_kernel_definitions_setting_write__5434f66c_u_kb9a0cb61__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd__nm_init() -> Arc<String> {
return Arc::new(String::from(" at the "));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd() -> Arc<String> { __nm_konst(5579278439270805307u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd", k_strata_kernel_definitions_setting_write__5434f66c_u_kc16890dd__nm_init) }

fn k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28__nm_init() -> Arc<String> {
return Arc::new(String::from(" level, which its definition does not allow"));
}

pub fn k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28() -> Arc<String> { __nm_konst(2107920592714963429u64, "k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28", k_strata_kernel_definitions_setting_write__5434f66c_u_kc6707a28__nm_init) }

pub fn k_strata_kernel_definitions_shape_fits_821e5d4e_u(mut a0: Tstrata_types_Shape, mut a1: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_9: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_16: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_18: u64 = 0u64;
let mut v_19: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_20: u8 = 0u8;
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_23: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_25: u64 = 0u64;
let mut v_26: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_27: u8 = 0u8;
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_30: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_32: u64 = 0u64;
let mut v_33: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_34: u8 = 0u8;
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_39: u64 = 0u64;
let mut v_40: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Shape::C0 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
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
r_42 = r_6;
}
__nm_Tstrata_types_Shape::C1 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_7 = __f0;
v_8 = __f1;
r_13 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_9 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_14 = __f0;
v_15 = __f1;
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_16 = __f0;
r_20 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_21 = __f0;
v_22 = __f1;
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_23 = __f0;
r_27 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_24 = __f0;
v_25 = __f1;
v_26 = __f2;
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_28 = __f0;
v_29 = __f1;
r_34 = 1u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_30 = __f0;
r_34 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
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
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_35 = __f0;
v_36 = __f1;
r_41 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_37 = __f0;
r_41 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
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

pub fn k_strata_kernel_definitions_step_id_65e9c68b(mut a0: Tstrata_types_TenantOperationStep) -> Arc<String> {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_6: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_12: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_13: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_17: Arc<String> = Arc::new(String::new());
let mut v_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_20: Arc<String> = Arc::new(String::new());
let mut v_21: Arc<String> = Arc::new(String::new());
let mut v_22: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut v_29: Arc<String> = Arc::new(String::new());
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut v_33: Arc<String> = Arc::new(String::new());
let mut v_34: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_35: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_36: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_37: Arc<String> = Arc::new(String::new());
let mut v_38: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_39: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_41: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_0 = __f0;
v_1 = __f1;
v_2 = __f2;
r_41 = v_0;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
v_6 = __f3;
r_41 = v_3;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
r_41 = v_7;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
v_13 = __f3;
v_14 = __f4;
v_15 = __f5;
v_16 = __f6;
r_41 = v_10;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_17 = __f0;
v_18 = __f1;
v_19 = __f2;
v_20 = __f3;
r_41 = v_17;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_21 = __f0;
v_22 = __f1;
v_23 = __f2;
v_24 = __f3;
r_41 = v_21;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_25 = __f0;
v_26 = __f1;
v_27 = __f2;
v_28 = __f3;
r_41 = v_25;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
v_32 = __f3;
r_41 = v_29;
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
v_36 = __f3;
r_41 = v_33;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
r_41 = v_37;
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea(mut a0: Tstrata_types_AutomationStep) -> Arc<Vec<Arc<String>>> {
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
let mut v_10: Arc<String> = Arc::new(String::new());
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
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5();
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2();
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7();
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d();
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9();
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
v_19 = __f3;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1();
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
v_23 = __f3;
v_24 = __f4;
v_25 = __f5;
v_26 = __f6;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011();
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f();
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_29 = __f0;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7();
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_30 = __f0;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7();
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
v_35 = __f4;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40();
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1();
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_39 = __f0;
v_40 = __f1;
v_41 = __f2;
v_42 = __f3;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e();
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7();
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_43 = __f0;
v_44 = __f1;
r_45 = k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47();
}
_ => {
__nm_trap();
}
}
}
return r_45;
}

fn k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("messages")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011() -> Arc<Vec<Arc<String>>> { __nm_konst(6522194745922580820u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011", k_strata_kernel_definitions_step_outputs_074a3eea_k2a91b011__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("record")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("version")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5() -> Arc<Vec<Arc<String>>> { __nm_konst(16344642432594559791u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5", k_strata_kernel_definitions_step_outputs_074a3eea_k50fda5f5__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("created")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("changed")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_2; let __v = Arc::new(String::from("deleted")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47() -> Arc<Vec<Arc<String>>> { __nm_konst(15873262421272340556u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47", k_strata_kernel_definitions_step_outputs_074a3eea_k79895f47__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("members")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("batches")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1() -> Arc<Vec<Arc<String>>> { __nm_konst(12895384521725938335u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1", k_strata_kernel_definitions_step_outputs_074a3eea_k83d0c7d1__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("item")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1() -> Arc<Vec<Arc<String>>> { __nm_konst(10111240062403117877u64, "k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1", k_strata_kernel_definitions_step_outputs_074a3eea_k9f2620e1__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("taken")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40() -> Arc<Vec<Arc<String>>> { __nm_konst(17655590703610492075u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40", k_strata_kernel_definitions_step_outputs_074a3eea_kaa865d40__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("delivery")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("status")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f() -> Arc<Vec<Arc<String>>> { __nm_konst(5547108695968106357u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f", k_strata_kernel_definitions_step_outputs_074a3eea_kab5d1a3f__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7() -> Arc<Vec<Arc<String>>> { __nm_konst(7304549282510830754u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7", k_strata_kernel_definitions_step_outputs_074a3eea_kc00cefd7__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("message")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9() -> Arc<Vec<Arc<String>>> { __nm_konst(7340072779417162310u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9", k_strata_kernel_definitions_step_outputs_074a3eea_kc25674d9__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("approved")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("by")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e() -> Arc<Vec<Arc<String>>> { __nm_konst(12166030955393884118u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e", k_strata_kernel_definitions_step_outputs_074a3eea_kc38f723e__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("version")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2() -> Arc<Vec<Arc<String>>> { __nm_konst(11521065738097465807u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2", k_strata_kernel_definitions_step_outputs_074a3eea_kc739a5c2__nm_init) }

fn k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("entry_sequence")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
return { let mut __t = t_1; let __v = Arc::new(String::from("balance")); __nm_push("strata.kernel.definitions.step_outputs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d() -> Arc<Vec<Arc<String>>> { __nm_konst(8062049867708565522u64, "k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d", k_strata_kernel_definitions_step_outputs_074a3eea_kd4dce70d__nm_init) }

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u(mut a0: Tstrata_kernel_definitions_StepCheck, mut a1: Arc<Vec<Tstrata_types_TenantOperationStep>>, mut a2: Tstd_Set_284063f7, mut a3: Tstd_Set_284063f7, mut a4: Arc<Vec<Arc<String>>>) -> Tstd_Tuple3_c152ec2d {
let mut t_0: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut t_1: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut t_2: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: u8 = 0u8;
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut r_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_26: Arc<String> = Arc::new(String::new());
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut x_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_33: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_37: Arc<String> = Arc::new(String::new());
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut x_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_45: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_49: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_51: Arc<String> = Arc::new(String::new());
let mut v_52: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut x_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_58: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_59: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_60: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_63: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_65: Arc<String> = Arc::new(String::new());
let mut v_66: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_67: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_68: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_70: Arc<String> = Arc::new(String::new());
let mut v_71: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut x_74: Arc<String> = Arc::new(String::new());
let mut t_75: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_81: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_82: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_83: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_87: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_89: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_92: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_93: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_97: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_98: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_99: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_100: Arc<String> = Arc::new(String::new());
let mut v_101: Arc<String> = Arc::new(String::new());
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut x_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_109: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_110: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: u8 = 0u8;
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Big = Big::default();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut r_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_122: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_123: Arc<String> = Arc::new(String::new());
let mut v_124: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_125: Arc<String> = Arc::new(String::new());
let mut v_126: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut x_129: Arc<String> = Arc::new(String::new());
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: u8 = 0u8;
let mut t_133: Big = Big::default();
let mut t_134: Big = Big::default();
let mut t_135: u8 = 0u8;
let mut t_136: u8 = 0u8;
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Big = Big::default();
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Arc<String> = Arc::new(String::new());
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Big = Big::default();
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut r_147: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_148: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_149: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_150: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_151: u64 = 0u64;
let mut t_152: u64 = 0u64;
let mut t_154: Tstrata_kernel_definitions_ReferenceCheck = Tstrata_kernel_definitions_ReferenceCheck::__nm_zero();
let mut x_155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_156: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut v_157: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_160: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_162: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_163: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_166: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_167: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_168: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_171: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_172: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_173: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_174: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_177: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_178: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_179: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_180: Arc<String> = Arc::new(String::new());
let mut v_181: Arc<String> = Arc::new(String::new());
let mut v_182: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_183: Arc<String> = Arc::new(String::new());
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut x_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_189: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_190: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_191: Arc<String> = Arc::new(String::new());
let mut v_192: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_193: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut x_197: Arc<String> = Arc::new(String::new());
let mut x_198: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_199: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_200: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_201: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_202: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_203: Arc<String> = Arc::new(String::new());
let mut v_204: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_205: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_206: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_207: Arc<String> = Arc::new(String::new());
let mut t_208: Arc<String> = Arc::new(String::new());
let mut x_209: Arc<String> = Arc::new(String::new());
let mut v_210: Arc<String> = Arc::new(String::new());
let mut t_211: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_212: u8 = 0u8;
let mut t_213: u8 = 0u8;
let mut t_214: Arc<String> = Arc::new(String::new());
let mut t_215: Arc<String> = Arc::new(String::new());
let mut t_216: Arc<String> = Arc::new(String::new());
let mut t_217: Arc<String> = Arc::new(String::new());
let mut t_218: Arc<String> = Arc::new(String::new());
let mut r_219: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_220: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_221: Arc<String> = Arc::new(String::new());
let mut t_222: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_223: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_224: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_225: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_227: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_228: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_229: u64 = 0u64;
let mut t_230: u64 = 0u64;
let mut v_232: Arc<String> = Arc::new(String::new());
let mut v_233: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_234: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_235: Arc<String> = Arc::new(String::new());
let mut v_236: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_237: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_238: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_239: Arc<String> = Arc::new(String::new());
let mut v_240: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_241: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_242: Arc<String> = Arc::new(String::new());
let mut v_243: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_244: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_245: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_246: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_247: Arc<String> = Arc::new(String::new());
let mut v_248: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_249: Arc<String> = Arc::new(String::new());
let mut v_250: Arc<String> = Arc::new(String::new());
let mut v_251: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_252: Arc<String> = Arc::new(String::new());
let mut v_253: Arc<String> = Arc::new(String::new());
let mut v_254: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_255: Arc<String> = Arc::new(String::new());
let mut v_256: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_257: Arc<String> = Arc::new(String::new());
let mut v_258: Arc<String> = Arc::new(String::new());
let mut v_259: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_260: Arc<String> = Arc::new(String::new());
let mut v_261: Arc<String> = Arc::new(String::new());
let mut v_262: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_263: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_264: Arc<String> = Arc::new(String::new());
let mut t_265: Arc<String> = Arc::new(String::new());
let mut t_266: Arc<String> = Arc::new(String::new());
let mut t_267: Arc<String> = Arc::new(String::new());
let mut t_268: Arc<String> = Arc::new(String::new());
let mut t_269: Arc<String> = Arc::new(String::new());
let mut t_270: Arc<String> = Arc::new(String::new());
let mut v_271: Arc<String> = Arc::new(String::new());
let mut v_272: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_273: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_274: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_275: Arc<String> = Arc::new(String::new());
let mut t_276: Arc<String> = Arc::new(String::new());
let mut t_277: Arc<String> = Arc::new(String::new());
let mut t_278: Arc<String> = Arc::new(String::new());
let mut t_279: Arc<String> = Arc::new(String::new());
let mut t_280: Arc<String> = Arc::new(String::new());
let mut v_281: Arc<String> = Arc::new(String::new());
let mut v_282: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_283: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_284: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_285: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_286: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_287: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut x_288: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_289: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
let mut x_290: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_291: Arc<String> = Arc::new(String::new());
let mut v_292: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_293: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_294: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_295: Arc<String> = Arc::new(String::new());
let mut t_296: Arc<String> = Arc::new(String::new());
let mut x_297: Arc<String> = Arc::new(String::new());
let mut t_298: Arc<String> = Arc::new(String::new());
let mut t_299: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_300: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut x_301: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_302: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_303: Tstd_Tuple3_c152ec2d = Tstd_Tuple3_c152ec2d::__nm_zero();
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
t_9 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_10 = __nm_cat(a0.f_3.clone(), &*{t_9});
t_11 = k_strata_kernel_debug_str_366768f8(x_6.clone());
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b();
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = { let mut __t = t_1.f_2; let __v = t_14; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_15 = t_1.f_2;
}
x_16 = r_15;
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_std_set_has_d3ea80de_u(t_17, a0.f_4.clone(), x_6.clone());
if (t_18) != 0 {
t_19 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_20 = __nm_cat(a0.f_3.clone(), &*{t_19});
t_21 = __nm_cat(t_20, &*{x_6.clone()});
t_22 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2();
t_23 = __nm_cat(t_21, &*{t_22});
r_24 = { let mut __t = x_16; let __v = t_23; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_24 = x_16;
}
x_25 = r_24;
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_26 = __f0;
v_27 = __f1;
v_28 = __f2;
t_29 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_30 = __nm_cat(a0.f_3.clone(), &*{t_29});
x_31 = __nm_cat(t_30, &*{x_6.clone()});
t_32 = a0.f_0.f_1.clone();
t_33 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_32 };
x_34 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0.f_0.clone(), x_31, v_27, v_28, t_33, x_25);
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = k_std_set_insert_9d1a40e7_u(t_35, t_1.f_0, x_6);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_36, f_1: t_1.f_1, f_2: x_34 };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_37 = __f0;
v_38 = __f1;
v_39 = __f2;
v_40 = __f3;
t_41 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_42 = __nm_cat(a0.f_3.clone(), &*{t_41});
x_43 = __nm_cat(t_42, &*{x_6});
t_44 = a0.f_0.f_1.clone();
t_45 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_44 };
x_46 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0.f_0.clone(), x_43.clone(), v_38, v_40, t_45, x_25);
t_47 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3();
t_48 = a0.f_0.f_1.clone();
t_49 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_48 };
x_50 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_46, x_43, t_47, v_39, t_49, 0u8);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_50 };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_51 = __f0;
v_52 = __f1;
v_53 = __f2;
t_54 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_55 = __nm_cat(a0.f_3.clone(), &*{t_54});
x_56 = __nm_cat(t_55, &*{x_6});
t_57 = k_std_map_empty_d25071cb();
t_58 = a0.f_0.f_1.clone();
t_59 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_58 };
x_60 = k_strata_kernel_definitions_written_proble_038c54d6_u(a0.f_0.clone(), x_56.clone(), v_52, t_57, t_59, x_25);
t_61 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3();
t_62 = a0.f_0.f_1.clone();
t_63 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_62 };
x_64 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_60, x_56, t_61, v_53, t_63, 0u8);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_64 };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_65 = __f0;
v_66 = __f1;
v_67 = __f2;
v_68 = __f3;
v_69 = __f4;
v_70 = __f5;
v_71 = __f6;
t_72 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_73 = __nm_cat(a0.f_3.clone(), &*{t_72});
x_74 = __nm_cat(t_73, &*{x_6});
t_75 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0.f_0.clone(), v_67);
x_76 = k_strata_kernel_definitions_report_85b650e6_u(t_75, x_74.clone(), x_25);
{ let __nm_s = v_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_82 = x_76;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_77 = __f0;
r_82 = x_76;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_78 = __f0;
t_79 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889();
t_80 = a0.f_0.f_1.clone();
t_81 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_80 };
r_82 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_76, x_74.clone(), t_79, v_78, t_81, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
{ let __nm_s = v_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_88 = x_83;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_84 = __f0;
t_85 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b();
t_86 = a0.f_0.f_1.clone();
t_87 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_86 };
r_88 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_83, x_74.clone(), t_85, v_84, t_87, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_89 = r_88;
t_90 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e();
t_91 = a0.f_0.f_1.clone();
t_92 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_91 };
x_93 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_89, x_74.clone(), t_90, v_69, t_92, 0u8);
{ let __nm_s = v_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_98 = x_93;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_94 = __f0;
t_95 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_96 = a0.f_0.f_1.clone();
t_97 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_96 };
r_98 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_93, x_74, t_95, v_94, t_97, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_99 = r_98;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_99 };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_100 = __f0;
v_101 = __f1;
v_102 = __f2;
v_103 = __f3;
t_104 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_105 = __nm_cat(a0.f_3.clone(), &*{t_104});
x_106 = __nm_cat(t_105, &*{x_6});
t_107 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_108 = a0.f_0.f_1.clone();
t_109 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_108 };
x_110 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_106.clone(), t_107, v_102, t_109, 0u8);
t_111 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_112 = __nm_bofu(((__nm_sblen(&*{v_103})) as u128));
t_113 = __nm_blt(t_111, t_112);
if (t_113) != 0 {
t_114 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85();
t_115 = __nm_cat(x_106, &*{t_114});
t_116 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_117 = __nm_bdec(t_116);
t_118 = __nm_cat(t_115, &*{t_117});
t_119 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36();
t_120 = __nm_cat(t_118, &*{t_119});
r_121 = { let mut __t = x_110; let __v = t_120; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_121 = x_110;
}
x_122 = r_121;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_122 };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_123 = __f0;
v_124 = __f1;
v_125 = __f2;
v_126 = __f3;
t_127 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_128 = __nm_cat(a0.f_3.clone(), &*{t_127});
x_129 = __nm_cat(t_128, &*{x_6});
t_130 = __nm_bofu((((v_124.len() as u64)) as u128));
t_131 = Big::S(2i64);
t_132 = __nm_blt(t_130, t_131);
t_133 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_134 = __nm_bofu((((v_124.len() as u64)) as u128));
t_135 = __nm_blt(t_133, t_134);
t_136 = ((t_132) | (t_135));
if (t_136) != 0 {
t_137 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6();
t_138 = __nm_cat(x_129.clone(), &*{t_137});
t_139 = k_strata_kernel_limits_MAX_LEDGER_TRANSACT_14652963(0u8);
t_140 = __nm_bdec(t_139);
t_141 = __nm_cat(t_138, &*{t_140});
t_142 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167();
t_143 = __nm_cat(t_141, &*{t_142});
t_144 = __nm_bofu((((v_124.len() as u64)) as u128));
t_145 = __nm_bdec(t_144);
t_146 = __nm_cat(t_143, &*{t_145});
r_147 = { let mut __t = x_25; let __v = t_146; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_147 = x_25;
}
x_148 = r_147;
t_149 = x_148;
t_151 = 0u64;
t_152 = (v_124.len() as u64);
'l_L_153: loop {
__nm_tick("strata.kernel.definitions.steps_problems");
if ((((t_151) >= (t_152)) as u8)) != 0 {
break 'l_L_153;
} else {
}
t_150 = v_124[__nm_ix(t_151)].clone();
t_154 = k_strata_kernel_definitions_ledger_unit_re_0e50094e_u(a0.f_0.clone(), t_150.f_1);
x_155 = k_strata_kernel_definitions_report_85b650e6_u(t_154, x_129.clone(), t_149);
{ let __nm_s = t_150.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_161 = x_155;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_156 = __f0;
r_161 = x_155;
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_157 = __f0;
t_158 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889();
t_159 = a0.f_0.f_1.clone();
t_160 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_159 };
r_161 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_155, x_129.clone(), t_158, v_157, t_160, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_162 = r_161;
{ let __nm_s = t_150.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_167 = x_162;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_163 = __f0;
t_164 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b();
t_165 = a0.f_0.f_1.clone();
t_166 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_165 };
r_167 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_162, x_129.clone(), t_164, v_163, t_166, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_168 = r_167;
t_169 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e();
t_170 = a0.f_0.f_1.clone();
t_171 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_170 };
x_172 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_168, x_129.clone(), t_169, t_150.f_3, t_171, 0u8);
t_149 = x_172;
t_151 = (t_151).wrapping_add(1u64);
}
x_173 = t_149;
{ let __nm_s = v_126;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_178 = x_173;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_174 = __f0;
t_175 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_176 = a0.f_0.f_1.clone();
t_177 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_176 };
r_178 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_173, x_129, t_175, v_174, t_177, 0u8);
}
_ => {
__nm_trap();
}
}
}
x_179 = r_178;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_179 };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_180 = __f0;
v_181 = __f1;
v_182 = __f2;
v_183 = __f3;
t_184 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_185 = __nm_cat(a0.f_3.clone(), &*{t_184});
x_186 = __nm_cat(t_185, &*{x_6});
t_187 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088();
t_188 = a0.f_0.f_1.clone();
t_189 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_188 };
x_190 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_186, t_187, v_182, t_189, 0u8);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_190 };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_191 = __f0;
v_192 = __f1;
v_193 = __f2;
v_194 = __f3;
t_195 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_196 = __nm_cat(a0.f_3.clone(), &*{t_195});
x_197 = __nm_cat(t_196, &*{x_6.clone()});
x_198 = k_strata_kernel_definitions_find_problems_47705862_u(a0.f_0.clone(), x_197, v_192, v_193, v_194, t_1.f_0.clone(), a0.f_1.clone(), x_25);
t_199 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_200 = k_std_set_insert_9d1a40e7_u(t_199, t_1.f_0, x_6.clone());
t_201 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_202 = k_std_set_insert_9d1a40e7_u(t_201, t_1.f_1, x_6);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_200, f_1: t_202, f_2: x_198 };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_203 = __f0;
v_204 = __f1;
v_205 = __f2;
v_206 = __f3;
t_207 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_208 = __nm_cat(a0.f_3.clone(), &*{t_207});
x_209 = __nm_cat(t_208, &*{x_6});
{ let __nm_s = v_204;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_BranchTest::C0(__f0) => {
v_210 = __f0;
t_211 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_212 = k_std_set_has_d3ea80de_u(t_211, t_1.f_1.clone(), v_210.clone());
t_213 = ((t_212) ^ (1u8));
if (t_213) != 0 {
t_214 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f();
t_215 = __nm_cat(x_209.clone(), &*{t_214});
t_216 = __nm_cat(t_215, &*{v_210});
t_217 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86();
t_218 = __nm_cat(t_216, &*{t_217});
r_219 = { let mut __t = x_25; let __v = t_218; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
} else {
r_219 = x_25;
}
r_224 = r_219;
}
__nm_Tstrata_types_BranchTest::C1(__f0) => {
v_220 = __f0;
t_221 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750();
t_222 = a0.f_0.f_1.clone();
t_223 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_222 };
r_224 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_209.clone(), t_221, v_220, t_223, 1u8);
}
_ => {
__nm_trap();
}
}
}
x_225 = r_224;
t_226 = k_std_array_concat_3be11c0c_u(v_205.clone(), v_206.clone());
t_227 = x_225;
t_229 = 0u64;
t_230 = (t_226.len() as u64);
'l_L_231: loop {
__nm_tick("strata.kernel.definitions.steps_problems");
if ((((t_229) >= (t_230)) as u8)) != 0 {
break 'l_L_231;
} else {
}
t_228 = t_226[__nm_ix(t_229)].clone();
{ let __nm_s = t_228.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_232 = __f0.clone();
v_233 = __f1.clone();
v_234 = __f2.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_235 = __f0.clone();
v_236 = __f1.clone();
v_237 = __f2.clone();
v_238 = __f3.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_239 = __f0.clone();
v_240 = __f1.clone();
v_241 = __f2.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_242 = __f0.clone();
v_243 = __f1.clone();
v_244 = __f2.clone();
v_245 = __f3.clone();
v_246 = __f4.clone();
v_247 = __f5.clone();
v_248 = __f6.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_249 = __f0.clone();
v_250 = __f1.clone();
v_251 = __f2.clone();
v_252 = __f3.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
v_255 = __f2.clone();
v_256 = __f3.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_257 = __f0.clone();
v_258 = __f1.clone();
v_259 = __f2.clone();
v_260 = __f3.clone();
r_285 = t_227;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_261 = __f0.clone();
v_262 = __f1.clone();
v_263 = __f2.clone();
v_264 = __f3.clone();
t_265 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_266 = __nm_cat(x_209.clone(), &*{t_265});
t_267 = k_strata_kernel_definitions_step_id_65e9c68b(t_228);
t_268 = __nm_cat(t_266, &*{t_267});
t_269 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995();
t_270 = __nm_cat(t_268, &*{t_269});
r_285 = { let mut __t = t_227; let __v = t_270; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_271 = __f0.clone();
v_272 = __f1.clone();
v_273 = __f2.clone();
v_274 = __f3.clone();
t_275 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8();
t_276 = __nm_cat(x_209.clone(), &*{t_275});
t_277 = k_strata_kernel_definitions_step_id_65e9c68b(t_228);
t_278 = __nm_cat(t_276, &*{t_277});
t_279 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995();
t_280 = __nm_cat(t_278, &*{t_279});
r_285 = { let mut __t = t_227; let __v = t_280; __nm_push("strata.kernel.definitions.steps_problems", &mut __t, __v); __t };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_281 = __f0.clone();
v_282 = __f1.clone();
v_283 = __f2.clone();
v_284 = __f3.clone();
r_285 = t_227;
}
_ => {
__nm_trap();
}
}
}
t_227 = r_285;
t_229 = (t_229).wrapping_add(1u64);
}
x_286 = t_227;
t_287 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(a0.clone(), v_205, t_1.f_0.clone(), t_1.f_1.clone(), x_286);
x_288 = t_287.f_2;
t_289 = k_strata_kernel_definitions_steps_problems_37a0d63c_u(a0.clone(), v_206, t_1.f_0.clone(), t_1.f_1.clone(), x_288);
x_290 = t_289.f_2;
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_290 };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_291 = __f0;
v_292 = __f1;
v_293 = __f2;
v_294 = __f3;
t_295 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff();
t_296 = __nm_cat(a0.f_3.clone(), &*{t_295});
x_297 = __nm_cat(t_296, &*{x_6});
t_298 = k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65();
t_299 = a0.f_0.f_1.clone();
t_300 = Tstrata_kernel_expr_TypeEnv { f_0: a0.f_2.clone(), f_1: t_1.f_0.clone(), f_2: a0.f_1.clone(), f_3: t_299 };
x_301 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_25, x_297.clone(), t_298, v_294, t_300, 0u8);
x_302 = k_strata_kernel_definitions_setting_write__5434f66c_u(a0.f_0.clone(), x_297, v_292, v_293, x_301);
r_303 = Tstd_Tuple3_c152ec2d { f_0: t_1.f_0, f_1: t_1.f_1, f_2: x_302 };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_303;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750() -> Arc<String> { __nm_konst(832168620883202819u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k01b88750__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a name"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b() -> Arc<String> { __nm_konst(9219658226106723511u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k0f9b824b__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b() -> Arc<String> { __nm_konst(13672771142623775293u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k3537227b__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85__nm_init() -> Arc<String> {
return Arc::new(String::from(": a reason is at most "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85() -> Arc<String> { __nm_konst(16965801364249055859u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k37343b85__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889() -> Arc<String> { __nm_konst(5811819094736689844u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k47d4b889__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff() -> Arc<String> { __nm_konst(14692800590454296407u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k4c2549ff__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36() -> Arc<String> { __nm_konst(14776601069504640859u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k70823b36__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8__nm_init() -> Arc<String> {
return Arc::new(String::from(": step "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8() -> Arc<String> { __nm_konst(17970395618845399318u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k73e520b8__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a find-record step before it"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86() -> Arc<String> { __nm_konst(17194842114266720275u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k74d05e86__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e() -> Arc<String> { __nm_konst(16060325192211171164u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k85af5e5e__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f__nm_init() -> Arc<String> {
return Arc::new(String::from(": tests "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f() -> Arc<String> { __nm_konst(8485859399921638019u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8bf7160f__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2__nm_init() -> Arc<String> {
return Arc::new(String::from(" has the name of an input"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2() -> Arc<String> { __nm_konst(7068872840747441775u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k8db0afd2__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3() -> Arc<String> { __nm_konst(6710242069429754433u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k95e946d3__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088() -> Arc<String> { __nm_konst(3608493513013576670u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k97f94088__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65() -> Arc<String> { __nm_konst(3384371429731786406u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65", k_strata_kernel_definitions_steps_problems_37a0d63c_u_k9e8dbd65__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167__nm_init() -> Arc<String> {
return Arc::new(String::from(" legs, not "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167() -> Arc<String> { __nm_konst(8925140313889686183u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167", k_strata_kernel_definitions_steps_problems_37a0d63c_u_kbb114167__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a find or a branch, which a branch does not hold"));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995() -> Arc<String> { __nm_konst(14313376312878674880u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995", k_strata_kernel_definitions_steps_problems_37a0d63c_u_kc6cc8995__nm_init) }

fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6__nm_init() -> Arc<String> {
return Arc::new(String::from(": a transaction has 2 to "));
}

pub fn k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6() -> Arc<String> { __nm_konst(10655960632829282540u64, "k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6", k_strata_kernel_definitions_steps_problems_37a0d63c_u_ke406cee6__nm_init) }

pub fn k_strata_kernel_definitions_successors_6c8b892d(mut a0: Tstrata_types_AutomationStepDef) -> Arc<Vec<Tstrata_types_StepName>> {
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
let mut v_10: Arc<String> = Arc::new(String::new());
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
let mut t_36: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_38: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_39: u32 = 0u32;
let mut v_40: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_43: Tstrata_types_DurationMs = Tstrata_types_DurationMs::__nm_zero();
let mut v_44: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut v_45: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_48: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_49: Tstd_Map_ce0fae1e = Tstd_Map_ce0fae1e::__nm_zero();
let mut r_50: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_52: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_53: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_StepName = Tstrata_types_StepName::__nm_zero();
let mut r_56: Arc<Vec<Tstrata_types_StepName>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_AutomationStep::C0(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C1(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C2(__f0, __f1) => {
v_5 = __f0;
v_6 = __f1;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0;
v_8 = __f1;
v_9 = __f2;
v_10 = __f3;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C4(__f0, __f1, __f2, __f3, __f4) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
v_14 = __f3;
v_15 = __f4;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C5(__f0, __f1, __f2, __f3) => {
v_16 = __f0;
v_17 = __f1;
v_18 = __f2;
v_19 = __f3;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_20 = __f0;
v_21 = __f1;
v_22 = __f2;
v_23 = __f3;
v_24 = __f4;
v_25 = __f5;
v_26 = __f6;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C7(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C8(__f0) => {
v_29 = __f0;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C9(__f0) => {
v_30 = __f0;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C10(__f0, __f1, __f2, __f3, __f4) => {
v_31 = __f0;
v_32 = __f1;
v_33 = __f2;
v_34 = __f3;
v_35 = __f4;
t_36 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
t_37 = { let mut __t = t_36; let __v = v_34; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
r_50 = { let mut __t = t_37; let __v = v_35; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C11(__f0, __f1, __f2) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
t_41 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
r_50 = { let mut __t = t_41; let __v = v_40; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C12(__f0, __f1, __f2, __f3) => {
v_42 = __f0;
v_43 = __f1;
v_44 = __f2;
v_45 = __f3;
t_46 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
t_47 = { let mut __t = t_46; let __v = v_44; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
r_50 = { let mut __t = t_47; let __v = v_45; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
__nm_Tstrata_types_AutomationStep::C13 => {
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
__nm_Tstrata_types_AutomationStep::C14(__f0, __f1) => {
v_48 = __f0;
v_49 = __f1;
r_50 = k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82();
}
_ => {
__nm_trap();
}
}
}
x_51 = r_50;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aee9d329::C0 => {
r_53 = x_51;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_52 = __f0;
r_53 = { let mut __t = x_51; let __v = v_52; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_aee9d329::C0 => {
r_56 = x_54;
}
__nm_Tstd_Option_aee9d329::C1(__f0) => {
v_55 = __f0;
r_56 = { let mut __t = x_54; let __v = v_55; __nm_push("strata.kernel.definitions.successors", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_56;
}

fn k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82__nm_init() -> Arc<Vec<Tstrata_types_StepName>> {
return Arc::new(Vec::<Tstrata_types_StepName>::new());
}

pub fn k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82() -> Arc<Vec<Tstrata_types_StepName>> { __nm_konst(12991985041400338106u64, "k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82", k_strata_kernel_definitions_successors_6c8b892d_ke89b8d82__nm_init) }

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TemplateId) -> Tstrata_kernel_definitions_ReferenceCheck {
let mut v_0: Tstd_Map_89c59361 = Tstd_Map_89c59361::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_2: u8 = 0u8;
let mut v_3: Tstd_Map_6067714f = Tstd_Map_6067714f::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>);
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
let mut x_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_2 = k_std_map_has_5bd37e71_u(t_1, v_0, a1.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_2) != 0 {
r_6 = 1u8;
} else {
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
r_5 = k_std_map_has_ed48918e_u(t_4, v_3, a1.clone());
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
x_7 = r_6;
t_8 = ((x_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3();
t_10 = __nm_cat(t_9, &*{a1.f_0});
t_11 = k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7();
t_12 = __nm_cat(t_10, &*{t_11});
r_13 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
} else {
r_13 = k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6();
}
return Tstrata_kernel_definitions_ReferenceCheck { v: Arc::new(__nm_Tstrata_kernel_definitions_ReferenceCheck::C0(r_13)) };
}

fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the tenant does not define"));
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7() -> Arc<String> { __nm_konst(2745215008158244665u64, "k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7", k_strata_kernel_definitions_template_refer_4c76fdfb_u_k74eb95a7__nm_init) }

fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6() -> Tstd_Option_ac72a09a { __nm_konst(17272093826472298802u64, "k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6", k_strata_kernel_definitions_template_refer_4c76fdfb_u_kb15d27e6__nm_init) }

fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3__nm_init() -> Arc<String> {
return Arc::new(String::from("names template "));
}

pub fn k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3() -> Arc<String> { __nm_konst(9058098656237079203u64, "k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3", k_strata_kernel_definitions_template_refer_4c76fdfb_u_keec721f3__nm_init) }

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_a4e5261e, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut x_2: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Big = Big::default();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut x_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_27: u8 = 0u8;
let mut x_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut r_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_38: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_39: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut r_44: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_47: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_48: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_49: u8 = 0u8;
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_55: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>);
let mut t_65: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut x_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut r_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_75: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_78: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_79: Tstd_Tuple2_bec4c5af = Tstd_Tuple2_bec4c5af::__nm_zero();
let mut t_80: u8 = 0u8;
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut r_84: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_85: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_86: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_87: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_88: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_89: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_90: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_91: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_92: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_93: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut t_94: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_95: Arc<String> = Arc::new(String::new());
let mut t_96: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut v_97: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut t_98: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut r_99: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut x_100: Tstd_Tuple2_4f77ba47 = Tstd_Tuple2_4f77ba47::__nm_zero();
let mut v_101: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_104: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut r_105: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_1 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7();
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_0 = __f0.clone();
r_1 = k_std_map_values_bef05adb(v_0);
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = k_strata_kernel_limits_MAX_TRIGGERS_2a438558(0u8);
t_4 = __nm_bofu((((x_2.len() as u64)) as u128));
t_5 = __nm_blt(t_3, t_4);
if (t_5) != 0 {
t_6 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a();
t_7 = __nm_bofu((((x_2.len() as u64)) as u128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1();
t_11 = __nm_cat(t_9, &*{t_10});
t_12 = k_strata_kernel_limits_MAX_TRIGGERS_2a438558(0u8);
t_13 = __nm_bdec(t_12);
t_14 = __nm_cat(t_11, &*{t_13});
r_15 = { let mut __t = a2; let __v = t_14; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_15 = a2;
}
x_16 = r_15;
t_17 = x_16;
t_19 = 0u64;
t_20 = (x_2.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.definitions.trigger_problems");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_2[__nm_ix(t_19)].clone();
t_22 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621();
t_23 = t_18.f_0.f_0;
x_24 = __nm_cat(t_22, &*{t_23});
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_27 = k_std_map_has_c4ce051a_u(t_26, v_25, t_18.f_3.clone());
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = ((x_28) ^ (1u8));
if (t_29) != 0 {
t_30 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815();
t_31 = __nm_cat(x_24.clone(), &*{t_30});
t_32 = t_18.f_3.f_0;
t_33 = __nm_cat(t_31, &*{t_32});
r_34 = { let mut __t = t_17; let __v = t_33; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_34 = t_17;
}
x_35 = r_34;
x_36 = k_strata_kernel_definitions_event_referenc_a2a1bcfd_u(a0.clone(), t_18.f_1.clone(), x_24.clone(), x_35);
{ let __nm_s = t_18.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_37 = __f0.clone();
t_38 = k_std_map_empty_709d5aea();
x_39 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_37.clone(), t_38);
t_40 = ((x_39.f_1) ^ (1u8));
if (t_40) != 0 {
t_41 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4();
t_42 = __nm_cat(x_24.clone(), &*{t_41});
t_43 = __nm_cat(t_42, &*{v_37.f_0});
r_44 = { let mut __t = x_36; let __v = t_43; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_44 = x_36;
}
r_99 = Tstd_Tuple2_4f77ba47 { f_0: x_39.f_0, f_1: r_44 };
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = k_std_map_empty_709d5aea();
x_48 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_45.clone(), t_47);
t_49 = ((x_48.f_1.clone()) ^ (1u8));
if (t_49) != 0 {
t_50 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4();
t_51 = __nm_cat(x_24.clone(), &*{t_50});
t_52 = __nm_cat(t_51, &*{v_45.f_0.clone()});
r_53 = { let mut __t = x_36; let __v = t_52; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_53 = x_36;
}
x_54 = r_53;
if (x_48.f_1) != 0 {
{ let __nm_s = v_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_75 = x_54;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0;
t_64 = { let __c0 = v_45.clone(); let __c1 = v_55.clone(); (Arc::new(move |_a0: Tstrata_types_WorkflowDef| -> u8 { k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_56(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowDef) -> u8>) };
t_65 = k_std_map_values_c92b1204(a0.f_7.clone());
x_66 = k_std_array_any_9f370724_u(t_64, t_65);
t_67 = ((x_66) ^ (1u8));
if (t_67) != 0 {
t_68 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2();
t_69 = __nm_cat(x_24.clone(), &*{t_68});
t_70 = __nm_cat(t_69, &*{v_45.f_0});
t_71 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = __nm_cat(t_72, &*{v_55});
r_74 = { let mut __t = x_54; let __v = t_73; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_74 = x_54;
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
} else {
r_76 = x_54;
}
r_99 = Tstd_Tuple2_4f77ba47 { f_0: x_48.f_0, f_1: r_76 };
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_77 = __f0.clone();
t_78 = k_std_map_empty_709d5aea();
x_79 = k_strata_kernel_definitions_object_fields_e3479ef6_u(a0.clone(), v_77.clone(), t_78);
t_80 = ((x_79.f_1) ^ (1u8));
if (t_80) != 0 {
t_81 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4();
t_82 = __nm_cat(x_24.clone(), &*{t_81});
t_83 = __nm_cat(t_82, &*{v_77.f_0});
r_84 = { let mut __t = x_36; let __v = t_83; __nm_push("strata.kernel.definitions.trigger_problems", &mut __t, __v); __t };
} else {
r_84 = x_36;
}
r_99 = Tstd_Tuple2_4f77ba47 { f_0: x_79.f_0, f_1: r_84 };
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_85 = __f0.clone();
t_86 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_86, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_87 = __f0.clone();
t_88 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_88, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_89 = __f0.clone();
t_90 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_90, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_91 = __f0.clone();
t_92 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_92, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_93 = __f0.clone();
t_94 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_94, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_95 = __f0.clone();
t_96 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_96, f_1: x_36 };
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_97 = __f0.clone();
t_98 = k_std_map_empty_709d5aea();
r_99 = Tstd_Tuple2_4f77ba47 { f_0: t_98, f_1: x_36 };
}
_ => {
__nm_trap();
}
}
}
x_100 = r_99;
{ let __nm_s = t_18.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_105 = x_100.f_1;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_101 = __f0;
t_102 = k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a();
t_103 = k_strata_kernel_definitions_event_params_5bae2f93(t_18.f_1);
t_104 = Tstrata_kernel_expr_TypeEnv { f_0: x_100.f_0, f_1: t_103, f_2: a1.clone(), f_3: a0.f_1.clone() };
r_105 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_100.f_1, x_24, t_102, v_101, t_104, 1u8);
}
_ => {
__nm_trap();
}
}
}
t_17 = r_105;
t_19 = (t_19).wrapping_add(1u64);
}
return t_17;
}

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a() -> Arc<String> { __nm_konst(6148273751558617208u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k1cf9657a__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown automation "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815() -> Arc<String> { __nm_konst(6261680943466747733u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k2fc47815__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7__nm_init() -> Arc<Vec<Tstrata_types_TriggerDef>> {
return Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7() -> Arc<Vec<Tstrata_types_TriggerDef>> { __nm_konst(8948570338557384578u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k433e78a7__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4() -> Arc<String> { __nm_konst(7690330087751584671u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k683c48f4__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1__nm_init() -> Arc<String> {
return Arc::new(String::from(" triggers is more than the maximum of "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1() -> Arc<String> { __nm_konst(5756455355135306059u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k799819b1__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a transition "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a() -> Arc<String> { __nm_konst(12918431517910661825u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_k9888720a__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2__nm_init() -> Arc<String> {
return Arc::new(String::from(": no workflow of "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2() -> Arc<String> { __nm_konst(1449623982611749368u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ka218cac2__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a() -> Arc<String> { __nm_konst(3524217257283224607u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_ke9d8732a__nm_init) }

fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621__nm_init() -> Arc<String> {
return Arc::new(String::from("trigger "));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621() -> Arc<String> { __nm_konst(4244592937762164920u64, "k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621", k_strata_kernel_definitions_trigger_proble_a04cafc6_u_kfe927621__nm_init) }

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_56(mut cp_57: Tstrata_types_ObjectTypeId, mut cp_61: Arc<String>, mut a0: Tstrata_types_WorkflowDef) -> u8 {
let mut t_58: u8 = 0u8;
let mut t_62: Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8> = (Arc::new(|_p0: Tstrata_types_WorkflowTransition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>);
let mut t_63: u8 = 0u8;
t_58 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, cp_57);
t_62 = { let __c0 = cp_61; (Arc::new(move |_a0: Tstrata_types_WorkflowTransition| -> u8 { k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_59(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowTransition) -> u8>) };
t_63 = k_std_array_any_72c0b847_u(t_62, a0.f_4);
return ((t_58) & (t_63));
}

pub fn k_strata_kernel_definitions_trigger_proble_a04cafc6_u_l_59(mut cp_60: Arc<String>, mut a0: Tstrata_types_WorkflowTransition) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_60});
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u(mut a0: Tstrata_types_ObjectTypeDef, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut x_10: Arc<String> = Arc::new(String::new());
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut r_24: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_32: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut v_36: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_38: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_41: u64 = 0u64;
let mut v_42: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_43: u8 = 0u8;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut r_58: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: u8 = 0u8;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut r_65: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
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
t_6 = a0.f_0.f_0.clone();
t_7 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = t_2.f_0.f_0;
x_10 = __nm_cat(t_8, &*{t_9});
x_11 = __nm_bofu((((t_2.f_1.len() as u64)) as u128));
t_12 = k_strata_kernel_limits_MIN_UNIQUE_FIELDS_6545d3e7(0u8);
t_13 = __nm_ble(t_12, x_11.clone());
t_14 = k_strata_kernel_limits_MAX_UNIQUE_FIELDS_52abc6d1(0u8);
t_15 = __nm_ble(x_11.clone(), t_14);
t_16 = ((t_13) & (t_15));
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
t_18 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d();
t_19 = __nm_cat(x_10.clone(), &*{t_18});
t_20 = __nm_bdec(x_11.clone());
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4();
t_23 = __nm_cat(t_21, &*{t_22});
r_24 = { let mut __t = t_1; let __v = t_23; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_24 = t_1;
}
x_25 = r_24;
t_26 = x_25;
t_28 = 0u64;
t_29 = (t_2.f_1.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.definitions.unique_problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_2.f_1[__nm_ix(t_28)].clone();
t_31 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_32 = k_std_map_get_57f6cd71_u(t_31, a0.f_2.clone(), t_27.clone());
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_33 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7();
t_34 = __nm_cat(x_10.clone(), &*{t_33});
t_35 = __nm_cat(t_34, &*{t_27.f_0});
r_50 = { let mut __t = t_26; let __v = t_35; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_36 = __f0;
{ let __nm_s = v_36.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_37 = __f0;
v_38 = __f1;
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_39 = __f0;
r_43 = 1u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_40 = __f0;
v_41 = __f1;
v_42 = __f2;
r_43 = 0u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_43 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_43) != 0 {
t_44 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963();
t_45 = __nm_cat(x_10.clone(), &*{t_44});
t_46 = __nm_cat(t_45, &*{t_27.f_0});
t_47 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30();
t_48 = __nm_cat(t_46, &*{t_47});
r_49 = { let mut __t = t_26; let __v = t_48; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_49 = t_26;
}
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_50;
t_28 = (t_28).wrapping_add(1u64);
}
x_51 = t_26;
t_52 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_53 = k_std_set_of_array_9490bc44_u(t_52, t_2.f_1);
t_54 = k_std_set_size_ba4be943(t_53);
t_55 = __nm_blt(t_54, x_11);
if (t_55) != 0 {
t_56 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722();
t_57 = __nm_cat(x_10.clone(), &*{t_56});
r_58 = { let mut __t = x_51; let __v = t_57; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_58 = x_51;
}
x_59 = r_58;
t_60 = k_std_str_trim_f3b21b62(t_2.f_2);
t_61 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d();
t_62 = __nm_seq(&*{t_60}, &*{t_61});
if (t_62) != 0 {
t_63 = k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea();
t_64 = __nm_cat(x_10, &*{t_63});
r_65 = { let mut __t = x_59; let __v = t_64; __nm_push("strata.kernel.definitions.unique_problems", &mut __t, __v); __t };
} else {
r_65 = x_59;
}
t_1 = r_65;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec() -> Arc<String> { __nm_konst(7895034072091270357u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k0579eaec__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown field "));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7() -> Arc<String> { __nm_konst(16164536779168119982u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k065e0aa7__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963() -> Arc<String> { __nm_konst(16056818328040479008u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k2222b963__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d() -> Arc<String> { __nm_konst(16894410778801896374u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k41e0b59d__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea__nm_init() -> Arc<String> {
return Arc::new(String::from(": a unique constraint needs a message"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea() -> Arc<String> { __nm_konst(5115434507424549208u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k630228ea__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30__nm_init() -> Arc<String> {
return Arc::new(String::from(" is a list field"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30() -> Arc<String> { __nm_konst(10548600532509674734u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30", k_strata_kernel_definitions_unique_problem_c2f2131d_u_k9a340d30__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722__nm_init() -> Arc<String> {
return Arc::new(String::from(": names a field twice"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722() -> Arc<String> { __nm_konst(2322414244284064152u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722", k_strata_kernel_definitions_unique_problem_c2f2131d_u_ka0cb5722__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4__nm_init() -> Arc<String> {
return Arc::new(String::from(" fields, not two to four"));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4() -> Arc<String> { __nm_konst(16179000659951808013u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4", k_strata_kernel_definitions_unique_problem_c2f2131d_u_kb3b74fa4__nm_init) }

fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a unique constraint names "));
}

pub fn k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d() -> Arc<String> { __nm_konst(11699613501235737463u64, "k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d", k_strata_kernel_definitions_unique_problem_c2f2131d_u_kefe51f9d__nm_init) }

pub fn k_strata_kernel_definitions_uniques_78652d1e(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<Vec<Tstrata_types_UniqueDef>> {
let mut v_0: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c9be13ba::C0 => {
r_1 = k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b();
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_1c697a39(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b__nm_init() -> Arc<Vec<Tstrata_types_UniqueDef>> {
return Arc::new(Vec::<Tstrata_types_UniqueDef>::new());
}

pub fn k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b() -> Arc<Vec<Tstrata_types_UniqueDef>> { __nm_konst(1983791465892162417u64, "k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b", k_strata_kernel_definitions_uniques_78652d1e_ke96d4c5b__nm_init) }

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_43abfc77, mut a4: Tstrata_kernel_expr_TypeEnv, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_6: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_8: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_13: u8 = 0u8;
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut r_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut r_20: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1, a2.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d();
t_3 = __nm_cat(t_2, &*{a2.f_0});
t_4 = __nm_cat(a1, &*{t_3});
r_20 = { let mut __t = a5; let __v = t_4; __nm_push("strata.kernel.definitions.written_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0;
t_6 = k_std_map_entries_72a575c4(a3);
t_7 = a5;
t_9 = 0u64;
t_10 = (t_6.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.definitions.written_problems");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_6[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_13 = k_std_map_has_e02d1ba1_u(t_12, v_5.f_2.clone(), t_8.f_0.clone());
if (t_13) != 0 {
r_18 = t_7;
} else {
t_14 = k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c();
t_15 = t_8.f_0.f_0.clone();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = __nm_cat(a1.clone(), &*{t_16});
r_18 = { let mut __t = t_7; let __v = t_17; __nm_push("strata.kernel.definitions.written_problems", &mut __t, __v); __t };
}
t_19 = t_8.f_0.f_0;
t_7 = k_strata_kernel_definitions_check_expr_f11bd369_u(r_18, a1.clone(), t_19, t_8.f_1, a4.clone(), 0u8);
t_9 = (t_9).wrapping_add(1u64);
}
r_20 = t_7;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d() -> Arc<String> { __nm_konst(14333459519102597443u64, "k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d", k_strata_kernel_definitions_written_proble_038c54d6_u_k3934271d__nm_init) }

fn k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown field "));
}

pub fn k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c() -> Arc<String> { __nm_konst(15254308552913768641u64, "k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c", k_strata_kernel_definitions_written_proble_038c54d6_u_k7dba5c3c__nm_init) }

pub fn k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(mut a0: u8) -> Big {
return Big::S(200i64);
}

pub fn k_strata_kernel_duties_SEPARATIONS_54ab75b5(mut a0: u8) -> Arc<Vec<Tstrata_kernel_duties_Separation>> {
let mut t_0: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_kernel_duties_Separation = Tstrata_kernel_duties_Separation::__nm_zero();
t_0 = k_strata_kernel_duties_SEPARATIONS_54ab75b5_k33745682();
t_1 = k_strata_kernel_duties_SEPARATIONS_54ab75b5_k48321fc9();
t_2 = k_strata_kernel_duties_SEPARATIONS_54ab75b5_ke2dd61c6();
t_3 = k_strata_kernel_ledger_LEDGER_POST_67b6508e(0u8);
t_4 = k_strata_kernel_duties_SEPARATIONS_54ab75b5_k1d451b11();
t_5 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_6 = Tstrata_kernel_duties_Separation { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_5 };
return { let mut __t = t_0; let __v = t_6; __nm_push("strata.kernel.duties.SEPARATIONS", &mut __t, __v); __t };
}

fn k_strata_kernel_duties_SEPARATIONS_54ab75b5_k1d451b11__nm_init() -> Arc<String> {
return Arc::new(String::from("reviews the ledger"));
}

pub fn k_strata_kernel_duties_SEPARATIONS_54ab75b5_k1d451b11() -> Arc<String> { __nm_konst(6258042334006432317u64, "k_strata_kernel_duties_SEPARATIONS_54ab75b5_k1d451b11", k_strata_kernel_duties_SEPARATIONS_54ab75b5_k1d451b11__nm_init) }

fn k_strata_kernel_duties_SEPARATIONS_54ab75b5_k33745682__nm_init() -> Arc<Vec<Tstrata_kernel_duties_Separation>> {
return Arc::new(Vec::<Tstrata_kernel_duties_Separation>::new());
}

pub fn k_strata_kernel_duties_SEPARATIONS_54ab75b5_k33745682() -> Arc<Vec<Tstrata_kernel_duties_Separation>> { __nm_konst(5496277224772631107u64, "k_strata_kernel_duties_SEPARATIONS_54ab75b5_k33745682", k_strata_kernel_duties_SEPARATIONS_54ab75b5_k33745682__nm_init) }

fn k_strata_kernel_duties_SEPARATIONS_54ab75b5_k48321fc9__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-adjust-and-review"));
}

pub fn k_strata_kernel_duties_SEPARATIONS_54ab75b5_k48321fc9() -> Arc<String> { __nm_konst(9075661984425833741u64, "k_strata_kernel_duties_SEPARATIONS_54ab75b5_k48321fc9", k_strata_kernel_duties_SEPARATIONS_54ab75b5_k48321fc9__nm_init) }

fn k_strata_kernel_duties_SEPARATIONS_54ab75b5_ke2dd61c6__nm_init() -> Arc<String> {
return Arc::new(String::from("posts ledger adjustments"));
}

pub fn k_strata_kernel_duties_SEPARATIONS_54ab75b5_ke2dd61c6() -> Arc<String> { __nm_konst(12350260919001687135u64, "k_strata_kernel_duties_SEPARATIONS_54ab75b5_ke2dd61c6", k_strata_kernel_duties_SEPARATIONS_54ab75b5_ke2dd61c6__nm_init) }

pub fn k_strata_kernel_duties_problems_53753172_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_f76c967d = Tstd_Map_f76c967d::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Big = Big::default();
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut r_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstd_Tuple2_88be949b>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Tstd_Tuple2_88be949b = Tstd_Tuple2_88be949b::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_36: Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8> = (Arc::new(|_p0: Tstrata_kernel_duties_Separation| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>);
let mut t_37: Arc<Vec<Tstrata_kernel_duties_Separation>> = Arc::new(Vec::new());
let mut t_38: u8 = 0u8;
let mut t_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut r_45: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_47: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut r_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: u8 = 0u8;
let mut t_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_71: u8 = 0u8;
let mut t_72: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut r_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: u8 = 0u8;
let mut t_92: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut r_98: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_99: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_100: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: u8 = 0u8;
let mut t_104: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_111: u8 = 0u8;
let mut t_112: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_113: u8 = 0u8;
let mut t_114: u8 = 0u8;
let mut t_115: u8 = 0u8;
let mut t_116: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut r_126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_127: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: u8 = 0u8;
let mut t_132: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut r_138: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_145: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_a89b1db4::C0 => {
r_145 = a1;
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(0u8);
t_2 = k_std_map_size_5f135411(v_0.clone());
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
t_4 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_5 = k_strata_kernel_duties_problems_53753172_u_k854cf8a3();
t_6 = k_std_map_size_5f135411(v_0.clone());
t_7 = __nm_bdec(t_6);
t_8 = k_strata_kernel_duties_problems_53753172_u_k72e089ec();
t_9 = k_strata_kernel_duties_MAX_SEPARATIONS_48621ed0(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
t_12 = __nm_cat(t_7, &*{t_11});
t_13 = __nm_cat(t_5, &*{t_12});
r_14 = { let mut __t = t_4; let __v = t_13; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_14 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_15 = k_std_map_entries_a313cfc4(v_0);
t_16 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_17 = t_16;
t_19 = 0u64;
t_20 = (t_15.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.duties.problems");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_15[__nm_ix(t_19)].clone();
t_22 = t_18.f_1.f_0.clone();
t_23 = k_strata_types_SeparationId_eq_c67f834d_u(t_18.f_0.clone(), t_22);
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
t_25 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_26 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_27 = t_18.f_0.f_0.clone();
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = k_strata_kernel_duties_problems_53753172_u_k540762bd();
t_30 = t_18.f_1.f_0.clone();
t_31 = __nm_cat(t_29, &*{t_30.f_0});
t_32 = __nm_cat(t_28, &*{t_31});
r_33 = { let mut __t = t_25; let __v = t_32; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_33 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_36 = { let __c0 = t_18.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_duties_Separation| -> u8 { k_strata_kernel_duties_problems_53753172_u_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_duties_Separation) -> u8>) };
t_37 = k_strata_kernel_duties_SEPARATIONS_54ab75b5(0u8);
t_38 = k_std_array_any_59c014e0_u(t_36, t_37);
if (t_38) != 0 {
t_39 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_40 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_41 = t_18.f_0.f_0.clone();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = k_strata_kernel_duties_problems_53753172_u_k7bb28ea4();
t_44 = __nm_cat(t_42, &*{t_43});
r_45 = { let mut __t = t_39; let __v = t_44; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_45 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_46 = t_18.f_1.f_1.clone();
t_47 = t_18.f_1.f_3.clone();
t_48 = k_strata_types_CapabilityName_eq_6c4686b9_u(t_46, t_47);
if (t_48) != 0 {
t_49 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_50 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_51 = t_18.f_0.f_0.clone();
t_52 = __nm_cat(t_50, &*{t_51});
t_53 = k_strata_kernel_duties_problems_53753172_u_kf3710b51();
t_54 = t_18.f_1.f_1.clone();
t_55 = k_strata_kernel_duties_problems_53753172_u_kc72b2dad();
t_56 = __nm_cat(t_54.f_0, &*{t_55});
t_57 = __nm_cat(t_53, &*{t_56});
t_58 = __nm_cat(t_52, &*{t_57});
r_59 = { let mut __t = t_49; let __v = t_58; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_59 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_60 = t_18.f_1.f_1.clone();
t_61 = k_std_str_trim_f3b21b62(t_60.f_0);
t_62 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_63 = k_std_eq_str_3d2bf7a2_u(t_61, t_62);
if (t_63) != 0 {
t_64 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_65 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_66 = t_18.f_0.f_0.clone();
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_duties_problems_53753172_u_kfe346fd5();
t_69 = __nm_cat(t_67, &*{t_68});
r_87 = { let mut __t = t_64; let __v = t_69; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
t_70 = t_18.f_1.f_1.clone();
t_71 = k_strata_kernel_capabilities_is_product_fo_509ee255(t_70.f_0);
t_72 = t_18.f_1.f_1.clone();
t_73 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0.clone(), t_72.f_0);
t_74 = ((t_73) ^ (1u8));
t_75 = ((t_71) & (t_74));
if (t_75) != 0 {
t_76 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_77 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_78 = t_18.f_0.f_0.clone();
t_79 = __nm_cat(t_77, &*{t_78});
t_80 = k_strata_kernel_duties_problems_53753172_u_kaaba4cfc();
t_81 = t_18.f_1.f_1.clone();
t_82 = k_strata_kernel_duties_problems_53753172_u_kd9be9c2b();
t_83 = __nm_cat(t_81.f_0, &*{t_82});
t_84 = __nm_cat(t_80, &*{t_83});
t_85 = __nm_cat(t_79, &*{t_84});
r_86 = { let mut __t = t_76; let __v = t_85; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_86 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
r_87 = r_86;
}
t_88 = t_18.f_1.f_2.clone();
t_89 = k_std_str_trim_f3b21b62(t_88);
t_90 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_91 = k_std_eq_str_3d2bf7a2_u(t_89, t_90);
if (t_91) != 0 {
t_92 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_93 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_94 = t_18.f_0.f_0.clone();
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = k_strata_kernel_duties_problems_53753172_u_kf68e0461();
t_97 = __nm_cat(t_95, &*{t_96});
r_98 = { let mut __t = t_92; let __v = t_97; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_98 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_99 = k_std_array_concat_2da9cacc_u(r_87, r_98);
t_100 = t_18.f_1.f_3.clone();
t_101 = k_std_str_trim_f3b21b62(t_100.f_0);
t_102 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_103 = k_std_eq_str_3d2bf7a2_u(t_101, t_102);
if (t_103) != 0 {
t_104 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_105 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_106 = t_18.f_0.f_0.clone();
t_107 = __nm_cat(t_105, &*{t_106});
t_108 = k_strata_kernel_duties_problems_53753172_u_k8f91ad5a();
t_109 = __nm_cat(t_107, &*{t_108});
r_127 = { let mut __t = t_104; let __v = t_109; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
t_110 = t_18.f_1.f_3.clone();
t_111 = k_strata_kernel_capabilities_is_product_fo_509ee255(t_110.f_0);
t_112 = t_18.f_1.f_3.clone();
t_113 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0.clone(), t_112.f_0);
t_114 = ((t_113) ^ (1u8));
t_115 = ((t_111) & (t_114));
if (t_115) != 0 {
t_116 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_117 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_118 = t_18.f_0.f_0.clone();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = k_strata_kernel_duties_problems_53753172_u_kaaba4cfc();
t_121 = t_18.f_1.f_3.clone();
t_122 = k_strata_kernel_duties_problems_53753172_u_kd9be9c2b();
t_123 = __nm_cat(t_121.f_0, &*{t_122});
t_124 = __nm_cat(t_120, &*{t_123});
t_125 = __nm_cat(t_119, &*{t_124});
r_126 = { let mut __t = t_116; let __v = t_125; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_126 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
r_127 = r_126;
}
t_128 = t_18.f_1.f_4;
t_129 = k_std_str_trim_f3b21b62(t_128);
t_130 = k_strata_kernel_duties_problems_53753172_u_kae65ac1b();
t_131 = k_std_eq_str_3d2bf7a2_u(t_129, t_130);
if (t_131) != 0 {
t_132 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
t_133 = k_strata_kernel_duties_problems_53753172_u_kb66d9c9a();
t_134 = t_18.f_0.f_0;
t_135 = __nm_cat(t_133, &*{t_134});
t_136 = k_strata_kernel_duties_problems_53753172_u_k8d73ebf3();
t_137 = __nm_cat(t_135, &*{t_136});
r_138 = { let mut __t = t_132; let __v = t_137; __nm_push("strata.kernel.duties.problems", &mut __t, __v); __t };
} else {
r_138 = k_strata_kernel_duties_problems_53753172_u_k034a74b7();
}
t_139 = k_std_array_concat_2da9cacc_u(r_127, r_138);
t_140 = k_std_array_concat_2da9cacc_u(t_99, t_139);
t_141 = k_std_array_concat_2da9cacc_u(r_59, t_140);
t_142 = k_std_array_concat_2da9cacc_u(r_45, t_141);
t_143 = k_std_array_concat_2da9cacc_u(r_33, t_142);
t_17 = k_std_array_concat_2da9cacc_u(t_17, t_143);
t_19 = (t_19).wrapping_add(1u64);
}
t_144 = k_std_array_concat_2da9cacc_u(r_14, t_17);
r_145 = k_std_array_concat_2da9cacc_u(a1, t_144);
}
_ => {
__nm_trap();
}
}
}
return r_145;
}

fn k_strata_kernel_duties_problems_53753172_u_k034a74b7__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_duties_problems_53753172_u_k034a74b7() -> Arc<Vec<Arc<String>>> { __nm_konst(2353382451049101311u64, "k_strata_kernel_duties_problems_53753172_u_k034a74b7", k_strata_kernel_duties_problems_53753172_u_k034a74b7__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k540762bd__nm_init() -> Arc<String> {
return Arc::new(String::from(": the key is not the id "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k540762bd() -> Arc<String> { __nm_konst(9865405213365220090u64, "k_strata_kernel_duties_problems_53753172_u_k540762bd", k_strata_kernel_duties_problems_53753172_u_k540762bd__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k72e089ec__nm_init() -> Arc<String> {
return Arc::new(String::from(" separations is more than the maximum of "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k72e089ec() -> Arc<String> { __nm_konst(10120068558703606618u64, "k_strata_kernel_duties_problems_53753172_u_k72e089ec", k_strata_kernel_duties_problems_53753172_u_k72e089ec__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k7bb28ea4__nm_init() -> Arc<String> {
return Arc::new(String::from(": the id is a separation of the platform"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k7bb28ea4() -> Arc<String> { __nm_konst(6706573845691607325u64, "k_strata_kernel_duties_problems_53753172_u_k7bb28ea4", k_strata_kernel_duties_problems_53753172_u_k7bb28ea4__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k854cf8a3__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k854cf8a3() -> Arc<String> { __nm_konst(11833193143550413814u64, "k_strata_kernel_duties_problems_53753172_u_k854cf8a3", k_strata_kernel_duties_problems_53753172_u_k854cf8a3__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k8d73ebf3__nm_init() -> Arc<String> {
return Arc::new(String::from(": the right duty needs a sentence"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k8d73ebf3() -> Arc<String> { __nm_konst(15453210276536339932u64, "k_strata_kernel_duties_problems_53753172_u_k8d73ebf3", k_strata_kernel_duties_problems_53753172_u_k8d73ebf3__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_k8f91ad5a__nm_init() -> Arc<String> {
return Arc::new(String::from(": the right capability needs a name"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_k8f91ad5a() -> Arc<String> { __nm_konst(6611915201063634028u64, "k_strata_kernel_duties_problems_53753172_u_k8f91ad5a", k_strata_kernel_duties_problems_53753172_u_k8f91ad5a__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kaaba4cfc__nm_init() -> Arc<String> {
return Arc::new(String::from(": capability "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kaaba4cfc() -> Arc<String> { __nm_konst(13795818894874483827u64, "k_strata_kernel_duties_problems_53753172_u_kaaba4cfc", k_strata_kernel_duties_problems_53753172_u_kaaba4cfc__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kae65ac1b__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_duties_problems_53753172_u_kae65ac1b() -> Arc<String> { __nm_konst(2995982477473095901u64, "k_strata_kernel_duties_problems_53753172_u_kae65ac1b", k_strata_kernel_duties_problems_53753172_u_kae65ac1b__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kb66d9c9a__nm_init() -> Arc<String> {
return Arc::new(String::from("separation "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kb66d9c9a() -> Arc<String> { __nm_konst(8381135375423287763u64, "k_strata_kernel_duties_problems_53753172_u_kb66d9c9a", k_strata_kernel_duties_problems_53753172_u_kb66d9c9a__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kc72b2dad__nm_init() -> Arc<String> {
return Arc::new(String::from(" twice"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kc72b2dad() -> Arc<String> { __nm_konst(458433992912902126u64, "k_strata_kernel_duties_problems_53753172_u_kc72b2dad", k_strata_kernel_duties_problems_53753172_u_kc72b2dad__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kd9be9c2b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is neither a platform capability nor declared in the tenant"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kd9be9c2b() -> Arc<String> { __nm_konst(9313241764549188259u64, "k_strata_kernel_duties_problems_53753172_u_kd9be9c2b", k_strata_kernel_duties_problems_53753172_u_kd9be9c2b__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kf3710b51__nm_init() -> Arc<String> {
return Arc::new(String::from(": it names the capability "));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kf3710b51() -> Arc<String> { __nm_konst(9997544586924356313u64, "k_strata_kernel_duties_problems_53753172_u_kf3710b51", k_strata_kernel_duties_problems_53753172_u_kf3710b51__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kf68e0461__nm_init() -> Arc<String> {
return Arc::new(String::from(": the left duty needs a sentence"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kf68e0461() -> Arc<String> { __nm_konst(16560749071160959065u64, "k_strata_kernel_duties_problems_53753172_u_kf68e0461", k_strata_kernel_duties_problems_53753172_u_kf68e0461__nm_init) }

fn k_strata_kernel_duties_problems_53753172_u_kfe346fd5__nm_init() -> Arc<String> {
return Arc::new(String::from(": the left capability needs a name"));
}

pub fn k_strata_kernel_duties_problems_53753172_u_kfe346fd5() -> Arc<String> { __nm_konst(3454578935240328450u64, "k_strata_kernel_duties_problems_53753172_u_kfe346fd5", k_strata_kernel_duties_problems_53753172_u_kfe346fd5__nm_init) }

pub fn k_strata_kernel_duties_problems_53753172_u_l_34(mut cp_35: Tstrata_types_SeparationId, mut a0: Tstrata_kernel_duties_Separation) -> u8 {
return k_std_eq_str_3d2bf7a2_u(a0.f_0, cp_35.f_0);
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>>) };
}

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a single reference to "));
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39() -> Arc<String> { __nm_konst(15497622482472899167u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39__nm_init) }

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285() -> Tstrata_types_Result_6525f067 { __nm_konst(8712327737373119228u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285__nm_init) }

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown object type "));
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857() -> Arc<String> { __nm_konst(7885535937850735270u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857__nm_init) }

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429() -> Arc<String> { __nm_konst(15457475985704835743u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429__nm_init) }

fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field "));
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542() -> Arc<String> { __nm_konst(8090204606513495668u64, "k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542", k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542__nm_init) }

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_0(mut cp_44: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_44; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_4: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_11: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut v_20: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_21: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: u8 = 0u8;
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_34: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_35: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_36: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_37: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut r_39: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_40: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_41: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut r_43: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_4 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(cp_3.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_72d7be2b_u(t_6, cp_2.f_3, v_5.clone());
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_8 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k5c0af857();
t_9 = __nm_cat(t_8, &*{cp_3});
r_40 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_9)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_12 = __f0;
t_13 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_14 = k_std_map_get_57f6cd71_u(t_13, v_10.f_2, v_12);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_15 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_ke71ea542();
t_16 = __nm_cat(t_15, &*{a0});
t_17 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_kb8b2e429();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = __nm_cat(t_18, &*{cp_3});
r_36 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_19)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_20 = __f0;
t_21 = k_strata_kernel_types_FieldType_ref_target_01044950(v_20.f_2);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
t_22 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39();
t_23 = __nm_cat(a0, &*{t_22});
t_24 = __nm_cat(t_23, &*{cp_3});
r_35 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_24)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_25 = __f0;
if (v_25.f_2) != 0 {
t_26 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39();
t_27 = __nm_cat(a0, &*{t_26});
t_28 = __nm_cat(t_27, &*{cp_3});
r_34 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_28)) };
} else {
t_29 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_25.f_0, v_5);
if (t_29) != 0 {
r_33 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k4c5e2285();
} else {
t_30 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d_k43a26a39();
t_31 = __nm_cat(a0, &*{t_30});
t_32 = __nm_cat(t_31, &*{cp_3});
r_33 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_32)) };
}
r_34 = r_33;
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
r_39 = r_36;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_37 = __f0;
t_38 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_37);
r_39 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_38)) };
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
r_43 = r_40;
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_41);
r_43 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(mut a0: Tstrata_kernel_expr_TypeEnv) -> Tstrata_kernel_model_core_tenant_rule_language_TypeEnv {
let mut t_0: Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>> = (Arc::new(|_p0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> { __nm_trap() }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>>);
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Result_6525f067 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>);
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>>);
let mut t_3: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_4: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
t_0 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(a0.clone());
t_1 = k_strata_kernel_expr_TypeEnv_follow_98027282(a0.clone());
t_2 = k_strata_kernel_expr_TypeEnv_ancestor_of_1882583d(a0.clone());
t_3 = k_strata_kernel_expr_TypeEnv_has_param_49feff54(a0.clone());
t_4 = k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(a0);
return Tstrata_kernel_model_core_tenant_rule_language_TypeEnv { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4 };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>>) };
}

fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field "));
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a() -> Arc<String> { __nm_konst(6804835340878447243u64, "k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a", k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a__nm_init) }

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_0(mut cp_34: Tstrata_kernel_expr_TypeEnv, mut a0: Tstd_Option_ac72a09a) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e> {
return { let __c0 = cp_34; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_5281cd8e { k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5281cd8e>) };
}

pub fn k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_l_1(mut cp_2: Tstrata_kernel_expr_TypeEnv, mut cp_3: Tstd_Option_ac72a09a, mut a0: Arc<String>) -> Tstrata_types_Result_5281cd8e {
let mut t_4: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_5: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_7: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut v_10: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_11: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_12: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_13: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_19: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_22: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut v_25: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_26: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut r_27: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_28: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut r_32: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut r_33: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
{ let __nm_s = cp_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_4 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = k_std_map_get_57f6cd71_u(t_6, cp_2.f_0, v_5);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_8 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a();
t_9 = __nm_cat(t_8, &*{a0});
r_12 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_9)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_expr_shape_of_type_4894fda3(v_10.f_2);
r_12 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_11)) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_12;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_13 = __f0;
t_14 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_13);
r_15 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_14)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_15;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0;
t_17 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_2, v_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_18 = __f0;
t_19 = k_strata_kernel_model_FieldId_new_e8fb91f0(a0.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_22 = k_std_map_get_57f6cd71_u(t_21, v_18.f_2, v_20);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_23 = k_strata_kernel_expr_TypeEnv_field_shape_d0b3d207_k80199d0a();
t_24 = __nm_cat(t_23, &*{a0});
r_27 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_24)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_expr_shape_of_type_4894fda3(v_25.f_2);
r_27 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C0(t_26)) };
}
_ => {
__nm_trap();
}
}
}
r_30 = r_27;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_28 = __f0;
t_29 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_28);
r_30 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(t_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_31 = __f0;
r_32 = Tstrata_types_Result_5281cd8e { v: Arc::new(__nm_Tstrata_types_Result_5281cd8e::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_6525f067 { k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_6525f067>) };
}

fn k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e() -> Tstrata_types_Result_6525f067 { __nm_konst(15123217349328074441u64, "k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e", k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e__nm_init) }

pub fn k_strata_kernel_expr_TypeEnv_follow_98027282_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> Tstrata_types_Result_6525f067 {
let mut t_2: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut r_5: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_2 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(cp_1, a0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_3 = __f0;
r_5 = k_strata_kernel_expr_TypeEnv_follow_98027282_k420db05e();
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_4 = __f0;
r_5 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_4)) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_param_49feff54_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> u8 {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_2, cp_1.f_1, a0);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae(mut a0: Tstrata_kernel_expr_TypeEnv) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_0(mut cp_1: Tstrata_kernel_expr_TypeEnv, mut a0: Arc<String>) -> u8 {
let mut t_4: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_5: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
t_4 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_5 = k_std_set_elements_7ed4fff1(cp_1.f_2);
return k_std_array_any_223d1bcd_u(t_4, t_5);
}

pub fn k_strata_kernel_expr_TypeEnv_has_role_2dc6deae_l_2(mut cp_3: Arc<String>, mut a0: Tstrata_types_RoleId) -> u8 {
return __nm_seq(&*{a0.f_0}, &*{cp_3});
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u(mut a0: Tstrata_kernel_expr_TypeEnv, mut a1: Arc<String>) -> Tstrata_types_Result_e536e12a {
let mut t_0: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut v_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_7: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut x_8: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut v_11: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut v_19: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_20: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_21: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_22: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut r_23: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_24: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut r_26: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
t_0 = k_strata_kernel_model_FieldId_new_e8fb91f0(a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_57f6cd71_u(t_2, a0.f_0, v_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_4 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e();
t_5 = __nm_cat(t_4, &*{a1});
r_23 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_5)) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_6 = __f0;
x_7 = v_6.f_2;
x_8 = k_strata_kernel_types_FieldType_ref_target_01044950(x_7);
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
t_9 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e();
t_10 = __nm_cat(a1, &*{t_9});
r_22 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_10)) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_11 = __f0;
if (v_11.f_2) != 0 {
t_12 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e();
t_13 = __nm_cat(a1, &*{t_12});
r_21 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_13)) };
} else {
t_14 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_72d7be2b_u(t_14, a0.f_3, v_11.f_0.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_16 = k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71();
t_17 = v_11.f_0.f_0;
t_18 = __nm_cat(t_16, &*{t_17});
r_20 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_18)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_19 = __f0;
r_20 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C0(v_19)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
}
r_22 = r_21;
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
r_26 = r_23;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_24 = __f0;
t_25 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_24);
r_26 = Tstrata_types_Result_e536e12a { v: Arc::new(__nm_Tstrata_types_Result_e536e12a::C1(t_25)) };
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown object type "));
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71() -> Arc<String> { __nm_konst(12448543831749260332u64, "k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71", k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k2f123c71__nm_init) }

fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a single reference"));
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e() -> Arc<String> { __nm_konst(17389514102730691365u64, "k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e", k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_k9c5fb38e__nm_init) }

fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field "));
}

pub fn k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e() -> Arc<String> { __nm_konst(7197517971343295781u64, "k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e", k_strata_kernel_expr_TypeEnv_target_e1eb2ecf_u_kc3fe891e__nm_init) }

pub fn k_strata_kernel_expr_shape_of_type_4894fda3(mut a0: Tstrata_types_FieldType) -> Tstrata_types_Shape {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a();
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc();
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336();
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a();
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af();
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a();
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a();
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

fn k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C3) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c() -> Tstrata_types_Shape { __nm_konst(17057180508090018966u64, "k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c", k_strata_kernel_expr_shape_of_type_4894fda3_k43ea601c__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C4) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a() -> Tstrata_types_Shape { __nm_konst(9238088361682484975u64, "k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a", k_strata_kernel_expr_shape_of_type_4894fda3_k50666b8a__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336() -> Tstrata_types_Shape { __nm_konst(16721096346188557914u64, "k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336", k_strata_kernel_expr_shape_of_type_4894fda3_k544f0336__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C1) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc() -> Tstrata_types_Shape { __nm_konst(8573683874082578224u64, "k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc", k_strata_kernel_expr_shape_of_type_4894fda3_k5614b6dc__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C5) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af() -> Tstrata_types_Shape { __nm_konst(17948641274992235868u64, "k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af", k_strata_kernel_expr_shape_of_type_4894fda3_kc29c95af__nm_init) }

fn k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C2) };
}

pub fn k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a() -> Tstrata_types_Shape { __nm_konst(7408546294938622518u64, "k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a", k_strata_kernel_expr_shape_of_type_4894fda3_kccb4b47a__nm_init) }

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = k_std_str_trim_f3b21b62(a1.clone());
t_1 = __nm_bofu(((__nm_sblen(&*{t_0})) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_13 = k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f();
} else {
t_4 = k_strata_kernel_capabilities_is_product_fo_509ee255(a1.clone());
t_5 = k_strata_kernel_capabilities_is_declared_8719de03_u(a0, a1.clone());
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_4) & (t_6));
if (t_7) != 0 {
t_8 = k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027();
t_9 = __nm_cat(t_8, &*{a1});
t_10 = k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610();
t_11 = __nm_cat(t_9, &*{t_10});
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
} else {
r_12 = k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9();
}
r_13 = r_12;
}
return r_13;
}

fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("a hold names the capability its approver needs")))) };
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f() -> Tstd_Option_ac72a09a { __nm_konst(6546664832922764576u64, "k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f", k_strata_kernel_holds_approver_problem_c6c0a820_u_k45ea362f__nm_init) }

fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9() -> Tstd_Option_ac72a09a { __nm_konst(15607582783445039899u64, "k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9", k_strata_kernel_holds_approver_problem_c6c0a820_u_k58f4a6d9__nm_init) }

fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027__nm_init() -> Arc<String> {
return Arc::new(String::from("capability "));
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027() -> Arc<String> { __nm_konst(10070209993951358726u64, "k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027", k_strata_kernel_holds_approver_problem_c6c0a820_u_k9af1c027__nm_init) }

fn k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610__nm_init() -> Arc<String> {
return Arc::new(String::from(" is neither a platform capability nor declared in the tenant"));
}

pub fn k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610() -> Arc<String> { __nm_konst(15927553232802227843u64, "k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610", k_strata_kernel_holds_approver_problem_c6c0a820_u_ka244f610__nm_init) }

pub fn k_strata_kernel_holds_condition_params_85a46f77_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_HoldTarget) -> Tstd_Set_284063f7 {
let mut v_0: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_1: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_4: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>);
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut r_12: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_13: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_20: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_0 = __f0;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_13 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_3 = k_std_map_get_086d788b_u(t_2, v_1, v_0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_12 = k_std_set_empty_f00da84b();
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Arc<String> { k_strata_kernel_holds_condition_params_85a46f77_u_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Arc<String>>) };
t_8 = Arc::new(Vec::<Arc<String>>::new());
t_9 = 0u64;
t_10 = (v_4.f_2.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.holds.condition_params");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(v_4.f_2[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.holds.condition_params", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
r_12 = k_std_set_of_array_7ceb5b19_u(t_5, t_8);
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
r_20 = r_13;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af();
r_20 = k_std_set_of_array_7ceb5b19_u(t_15, t_16);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92();
r_20 = k_std_set_of_array_7ceb5b19_u(t_18, t_19);
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

fn k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("principal")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("team")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("role")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("action")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("invitation")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
return { let mut __t = t_5; let __v = Arc::new(String::from("address")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af() -> Arc<Vec<Arc<String>>> { __nm_konst(4114159818685823482u64, "k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af", k_strata_kernel_holds_condition_params_85a46f77_u_k4de9b6af__nm_init) }

fn k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("setting")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("level")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("team")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
return { let mut __t = t_3; let __v = Arc::new(String::from("value")); __nm_push("strata.kernel.holds.condition_params", &mut __t, __v); __t };
}

pub fn k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92() -> Arc<Vec<Arc<String>>> { __nm_konst(11125581062398559997u64, "k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92", k_strata_kernel_holds_condition_params_85a46f77_u_k945b3c92__nm_init) }

pub fn k_strata_kernel_holds_condition_params_85a46f77_u_l_6(mut a0: Tstrata_types_TenantOperationInput) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_kernel_holds_problems_9f278cba_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_b34b1416 = Tstd_Map_b34b1416::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Big = Big::default();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstd_Tuple2_01560dd5>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Tstd_Tuple2_01560dd5 = Tstd_Tuple2_01560dd5::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut x_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut r_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut r_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut v_43: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_44: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_46: u8 = 0u8;
let mut v_47: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut v_49: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_50: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_51: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_52: u8 = 0u8;
let mut r_53: u8 = 0u8;
let mut x_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut r_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_73: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: u8 = 0u8;
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Big = Big::default();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut r_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_89: Tstrata_types_HoldTarget = Tstrata_types_HoldTarget::__nm_zero();
let mut x_90: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_91: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_92: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut x_93: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_94: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_95: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut r_97: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_98: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_22.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ad3387a8::C0 => {
r_98 = a1;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(0u8);
t_2 = k_std_map_size_859c9dce(v_0.clone());
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
t_4 = k_strata_kernel_holds_problems_9f278cba_u_k58979ada();
t_5 = k_std_map_size_859c9dce(v_0.clone());
t_6 = __nm_bdec(t_5);
t_7 = k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79();
t_8 = k_strata_kernel_limits_MAX_HOLD_RULES_12f9d6d0(0u8);
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(t_7, &*{t_9});
t_11 = __nm_cat(t_6, &*{t_10});
t_12 = __nm_cat(t_4, &*{t_11});
r_13 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_13 = a1;
}
x_14 = r_13;
t_15 = k_std_map_entries_2fe3e1f8(v_0);
t_16 = x_14;
t_18 = 0u64;
t_19 = (t_15.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.holds.problems");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = t_15[__nm_ix(t_18)].clone();
t_21 = k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95();
t_22 = t_17.f_0.f_0.clone();
x_23 = __nm_cat(t_21, &*{t_22});
t_24 = t_17.f_1.f_0.clone();
t_25 = k_strata_types_HoldRuleId_eq_56e07f29_u(t_17.f_0, t_24);
t_26 = ((t_25) ^ (1u8));
if (t_26) != 0 {
t_27 = k_strata_kernel_holds_problems_9f278cba_u_kb1143289();
t_28 = t_17.f_1.f_0.clone();
t_29 = __nm_cat(t_27, &*{t_28.f_0});
t_30 = __nm_cat(x_23.clone(), &*{t_29});
r_31 = { let mut __t = t_16; let __v = t_30; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_31 = t_16;
}
x_32 = r_31;
t_33 = t_17.f_1.f_1.clone();
t_34 = k_std_str_trim_f3b21b62(t_33);
t_35 = __nm_bofu(((__nm_sblen(&*{t_34})) as u128));
t_36 = Big::S(0i64);
t_37 = __nm_beq(t_35, t_36);
if (t_37) != 0 {
t_38 = k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa();
t_39 = __nm_cat(x_23.clone(), &*{t_38});
r_40 = { let mut __t = x_32; let __v = t_39; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_40 = x_32;
}
x_41 = r_40;
t_42 = t_17.f_1.f_2.clone();
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_HoldTarget::C0(__f0) => {
v_43 = __f0;
{ let __nm_s = a0.f_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_46 = k_std_map_has_62d58222_u(t_45, v_44, v_43);
}
_ => {
__nm_trap();
}
}
}
r_53 = r_46;
}
__nm_Tstrata_types_HoldTarget::C1(__f0) => {
v_47 = __f0;
t_48 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
r_53 = k_std_map_has_17017063_u(t_48, a0.f_2.clone(), v_47);
}
__nm_Tstrata_types_HoldTarget::C2(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_settings_definition_4873b07d_u(a0.clone(), v_49);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_52 = 0u8;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_51 = __f0;
r_52 = 1u8;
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
x_54 = r_53;
t_55 = ((x_54) ^ (1u8));
if (t_55) != 0 {
t_56 = k_strata_kernel_holds_problems_9f278cba_u_k75864474();
t_57 = t_17.f_1.f_2.clone();
t_58 = k_strata_kernel_debug_types_HoldTarget_02a345d1(t_57);
t_59 = k_strata_kernel_holds_problems_9f278cba_u_ka2155b02();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = __nm_cat(t_56, &*{t_60});
t_62 = __nm_cat(x_23.clone(), &*{t_61});
r_63 = { let mut __t = x_41; let __v = t_62; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_63 = x_41;
}
x_64 = r_63;
t_65 = t_17.f_1.f_4.clone();
t_66 = k_strata_kernel_holds_approver_problem_c6c0a820_u(a0.clone(), t_65.f_0);
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_71 = x_64;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_67 = __f0;
t_68 = k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4();
t_69 = __nm_cat(t_68, &*{v_67});
t_70 = __nm_cat(x_23.clone(), &*{t_69});
r_71 = { let mut __t = x_64; let __v = t_70; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
t_73 = t_17.f_1.f_3.clone();
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_97 = x_72;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_74 = __f0;
x_75 = k_strata_kernel_definitions_expr_nodes_9ca76adc(v_74.clone());
t_76 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_77 = __nm_blt(t_76, x_75.clone());
if (t_77) != 0 {
t_78 = k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c();
t_79 = __nm_bdec(x_75);
t_80 = k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0();
t_81 = k_strata_kernel_limits_MAX_CONDITION_NODES_de8aa889(0u8);
t_82 = __nm_bdec(t_81);
t_83 = __nm_cat(t_80, &*{t_82});
t_84 = __nm_cat(t_79, &*{t_83});
t_85 = __nm_cat(t_78, &*{t_84});
t_86 = __nm_cat(x_23.clone(), &*{t_85});
r_87 = { let mut __t = x_72; let __v = t_86; __nm_push("strata.kernel.holds.problems", &mut __t, __v); __t };
} else {
r_87 = x_72;
}
x_88 = r_87;
t_89 = t_17.f_1.f_2;
x_90 = k_strata_kernel_holds_condition_params_85a46f77_u(a0.clone(), t_89);
t_91 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_92 = k_std_map_keys_ba6a3fde(a0.f_2.clone());
x_93 = k_std_set_of_array_d69bd383_u(t_91, t_92);
t_94 = k_std_map_empty_709d5aea();
x_95 = Tstrata_kernel_expr_TypeEnv { f_0: t_94, f_1: x_90, f_2: x_93, f_3: a0.f_1.clone() };
t_96 = k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58();
r_97 = k_strata_kernel_definitions_check_expr_f11bd369_u(x_88, x_23, t_96, v_74, x_95, 1u8);
}
_ => {
__nm_trap();
}
}
}
t_16 = r_97;
t_18 = (t_18).wrapping_add(1u64);
}
r_98 = t_16;
}
_ => {
__nm_trap();
}
}
}
return r_98;
}

fn k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95__nm_init() -> Arc<String> {
return Arc::new(String::from("hold rule "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95() -> Arc<String> { __nm_konst(782936047306947362u64, "k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95", k_strata_kernel_holds_problems_9f278cba_u_k1cf14b95__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes, more than the maximum of "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0() -> Arc<String> { __nm_konst(5586045515195269771u64, "k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0", k_strata_kernel_holds_problems_9f278cba_u_k3a7a6fa0__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k58979ada__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k58979ada() -> Arc<String> { __nm_konst(1957286671176829839u64, "k_strata_kernel_holds_problems_9f278cba_u_k58979ada", k_strata_kernel_holds_problems_9f278cba_u_k58979ada__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c__nm_init() -> Arc<String> {
return Arc::new(String::from(": its condition has "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c() -> Arc<String> { __nm_konst(5973008396220073698u64, "k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c", k_strata_kernel_holds_problems_9f278cba_u_k62b7c80c__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k75864474__nm_init() -> Arc<String> {
return Arc::new(String::from(": its target "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k75864474() -> Arc<String> { __nm_konst(13030839962002296045u64, "k_strata_kernel_holds_problems_9f278cba_u_k75864474", k_strata_kernel_holds_problems_9f278cba_u_k75864474__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58() -> Arc<String> { __nm_konst(2748272383559491211u64, "k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58", k_strata_kernel_holds_problems_9f278cba_u_k90dbdc58__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_ka2155b02__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not exist"));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_ka2155b02() -> Arc<String> { __nm_konst(1343901948060282074u64, "k_strata_kernel_holds_problems_9f278cba_u_ka2155b02", k_strata_kernel_holds_problems_9f278cba_u_ka2155b02__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_kb1143289__nm_init() -> Arc<String> {
return Arc::new(String::from(": the key is not the id "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_kb1143289() -> Arc<String> { __nm_konst(4961915724136871195u64, "k_strata_kernel_holds_problems_9f278cba_u_kb1143289", k_strata_kernel_holds_problems_9f278cba_u_kb1143289__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4() -> Arc<String> { __nm_konst(755511169435938798u64, "k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4", k_strata_kernel_holds_problems_9f278cba_u_kca4f3fb4__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa__nm_init() -> Arc<String> {
return Arc::new(String::from(": a hold rule needs a label"));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa() -> Arc<String> { __nm_konst(17399172154880795250u64, "k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa", k_strata_kernel_holds_problems_9f278cba_u_ke61bdcaa__nm_init) }

fn k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79__nm_init() -> Arc<String> {
return Arc::new(String::from(" hold rules is more than the maximum of "));
}

pub fn k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79() -> Arc<String> { __nm_konst(14360394278898101541u64, "k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79", k_strata_kernel_holds_problems_9f278cba_u_ke69b8b79__nm_init) }

pub fn k_strata_kernel_ledger_LEDGER_POST_67b6508e(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_LEDGER_POST_67b6508e_k87ec8d21();
}

fn k_strata_kernel_ledger_LEDGER_POST_67b6508e_k87ec8d21__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-post"));
}

pub fn k_strata_kernel_ledger_LEDGER_POST_67b6508e_k87ec8d21() -> Arc<String> { __nm_konst(15760015099266558632u64, "k_strata_kernel_ledger_LEDGER_POST_67b6508e_k87ec8d21", k_strata_kernel_ledger_LEDGER_POST_67b6508e_k87ec8d21__nm_init) }

pub fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5();
}

fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-read"));
}

pub fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5() -> Arc<String> { __nm_konst(17003404882457579319u64, "k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5", k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5__nm_init) }

pub fn k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(mut a0: u8) -> Big {
return Big::S(8i64);
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Big = Big::default();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Big = Big::default();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Big = Big::default();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut v_35: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_36: Big = Big::default();
let mut r_37: Big = Big::default();
let mut x_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Big = Big::default();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstd_Tuple2_6b78a7a0>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_53: Tstd_Tuple2_6b78a7a0 = Tstd_Tuple2_6b78a7a0::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_57: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut r_65: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut v_68: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut x_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: u8 = 0u8;
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: u8 = 0u8;
let mut t_75: u8 = 0u8;
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Big = Big::default();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut r_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_89: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_90: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_92: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_93: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_94: u64 = 0u64;
let mut t_95: u64 = 0u64;
let mut t_97: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut r_105: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_106: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_109: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_110: u64 = 0u64;
let mut t_111: u64 = 0u64;
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_15.clone();
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_113 = a1;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_0 = __f0.clone();
t_1 = k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(0u8);
t_2 = k_std_map_size_8631b0f4(v_0.f_0.clone());
t_3 = __nm_blt(t_1, t_2);
if (t_3) != 0 {
t_4 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b();
t_5 = k_std_map_size_8631b0f4(v_0.f_0.clone());
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(t_4, &*{t_6});
t_8 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_limits_MAX_LEDGER_UNITS_15bb57fc(0u8);
t_11 = __nm_bdec(t_10);
t_12 = __nm_cat(t_9, &*{t_11});
r_13 = { let mut __t = a1; let __v = t_12; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_13 = a1;
}
x_14 = r_13;
t_15 = k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(0u8);
t_16 = k_std_map_size_25989d45(v_0.f_1.clone());
t_17 = __nm_blt(t_15, t_16);
if (t_17) != 0 {
t_18 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b();
t_19 = k_std_map_size_25989d45(v_0.f_1.clone());
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(t_18, &*{t_20});
t_22 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_limits_MAX_LEDGER_POOLS_d699db06(0u8);
t_25 = __nm_bdec(t_24);
t_26 = __nm_cat(t_23, &*{t_25});
r_27 = { let mut __t = x_14; let __v = t_26; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_27 = x_14;
}
x_28 = r_27;
t_29 = Big::S(0i64);
t_30 = t_29;
t_32 = 0u64;
t_33 = (v_0.f_2.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = v_0.f_2[__nm_ix(t_32)].clone();
{ let __nm_s = t_31.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_37 = t_30;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_35 = __f0;
t_36 = Big::S(1i64);
r_37 = __nm_badd(t_30, t_36);
}
_ => {
__nm_trap();
}
}
}
t_30 = r_37;
t_32 = (t_32).wrapping_add(1u64);
}
x_38 = t_30;
t_39 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_40 = __nm_blt(t_39, x_38.clone());
if (t_40) != 0 {
t_41 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b();
t_42 = __nm_bdec(x_38);
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_limits_MAX_LEDGER_ACCOUNT__7bea6e88(0u8);
t_47 = __nm_bdec(t_46);
t_48 = __nm_cat(t_45, &*{t_47});
r_49 = { let mut __t = x_28; let __v = t_48; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_49 = x_28;
}
x_50 = r_49;
t_51 = k_std_map_entries_3eabed40(v_0.f_0.clone());
t_52 = x_50;
t_54 = 0u64;
t_55 = (t_51.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_51[__nm_ix(t_54)].clone();
t_57 = t_53.f_1.f_0.clone();
t_58 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_57, t_53.f_0.clone());
t_59 = ((t_58) ^ (1u8));
if (t_59) != 0 {
t_60 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d();
t_61 = t_53.f_0.f_0.clone();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364();
t_64 = __nm_cat(t_62, &*{t_63});
r_65 = { let mut __t = t_52; let __v = t_64; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_65 = t_52;
}
x_66 = r_65;
t_67 = t_53.f_1.f_2;
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28ed1865::C0 => {
r_89 = x_66;
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_68 = __f0;
x_69 = __nm_bofu(((v_68.f_1) as u128));
t_70 = Big::S(1i64);
t_71 = __nm_ble(t_70, x_69.clone());
t_72 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_73 = __nm_ble(x_69.clone(), t_72);
t_74 = ((t_71) & (t_73));
t_75 = ((t_74) ^ (1u8));
if (t_75) != 0 {
t_76 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d();
t_77 = t_53.f_0.f_0;
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_82 = __nm_bdec(t_81);
t_83 = __nm_cat(t_80, &*{t_82});
t_84 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775();
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = __nm_bdec(x_69);
t_87 = __nm_cat(t_85, &*{t_86});
r_88 = { let mut __t = x_66; let __v = t_87; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_88 = x_66;
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
t_52 = r_89;
t_54 = (t_54).wrapping_add(1u64);
}
x_90 = t_52;
t_91 = k_std_map_entries_e2bdb017(v_0.f_1.clone());
t_92 = x_90;
t_94 = 0u64;
t_95 = (t_91.len() as u64);
'l_L_96: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_94) >= (t_95)) as u8)) != 0 {
break 'l_L_96;
} else {
}
t_93 = t_91[__nm_ix(t_94)].clone();
t_97 = t_93.f_1.f_0.clone();
t_98 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_97, t_93.f_0.clone());
t_99 = ((t_98) ^ (1u8));
if (t_99) != 0 {
t_100 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f();
t_101 = t_93.f_0.f_0.clone();
t_102 = __nm_cat(t_100, &*{t_101});
t_103 = k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364();
t_104 = __nm_cat(t_102, &*{t_103});
r_105 = { let mut __t = t_92; let __v = t_104; __nm_push("strata.kernel.ledger.declaration_problems", &mut __t, __v); __t };
} else {
r_105 = t_92;
}
x_106 = r_105;
t_92 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u(v_0.clone(), t_93.f_0, t_93.f_1, x_106);
t_94 = (t_94).wrapping_add(1u64);
}
x_107 = t_92;
t_108 = x_107;
t_110 = 0u64;
t_111 = (v_0.f_2.len() as u64);
'l_L_112: loop {
__nm_tick("strata.kernel.ledger.declaration_problems");
if ((((t_110) >= (t_111)) as u8)) != 0 {
break 'l_L_112;
} else {
}
t_109 = v_0.f_2[__nm_ix(t_110)].clone();
t_108 = k_strata_kernel_ledger_limit_problems_6737f82c_u(a0.clone(), t_109, t_108);
t_110 = (t_110).wrapping_add(1u64);
}
r_113 = t_108;
}
_ => {
__nm_trap();
}
}
}
return r_113;
}

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49__nm_init() -> Arc<String> {
return Arc::new(String::from(": an expiry is one to "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49() -> Arc<String> { __nm_konst(16900245817477328425u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k0f7a9a49__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775__nm_init() -> Arc<String> {
return Arc::new(String::from(" periods, not "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775() -> Arc<String> { __nm_konst(8149164710228854166u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k1b3bb775__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger pool "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f() -> Arc<String> { __nm_konst(5279314515157962954u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k259a887f__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b() -> Arc<String> { __nm_konst(13320656840815991802u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k74ff415b__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger unit "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d() -> Arc<String> { __nm_konst(6972936506779537642u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_k786eab8d__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger units is more than the maximum of "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48() -> Arc<String> { __nm_konst(5797882790190814507u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kbd48bb48__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364__nm_init() -> Arc<String> {
return Arc::new(String::from(": declared under another name"));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364() -> Arc<String> { __nm_konst(48663421452667918u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kc0d76364__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger pools is more than the maximum of "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85() -> Arc<String> { __nm_konst(6991683261668935142u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_ke01a1b85__nm_init) }

fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb__nm_init() -> Arc<String> {
return Arc::new(String::from(" ledger account limits is more than the maximum of "));
}

pub fn k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb() -> Arc<String> { __nm_konst(15843165469499562689u64, "k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb", k_strata_kernel_ledger_declaration_problem_8b638d7c_u_kf68aa2eb__nm_init) }

pub fn k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(mut a0: u8) -> Big {
return Big::S(36i64);
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerLimit, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_9: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_34: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_36: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut r_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Big = Big::default();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Big = Big::default();
let mut t_54: u8 = 0u8;
let mut t_55: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Big = Big::default();
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut r_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_68: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_69: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_70: u8 = 0u8;
let mut t_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Big = Big::default();
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Big = Big::default();
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut r_85: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_89: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_90: i64 = 0i64;
let mut t_91: Big = Big::default();
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut t_95: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Big = Big::default();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut r_106: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_108: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_109: i64 = 0i64;
let mut t_110: Big = Big::default();
let mut t_111: Big = Big::default();
let mut t_112: Big = Big::default();
let mut t_113: u8 = 0u8;
let mut t_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Big = Big::default();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut r_125: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_128: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_129: u64 = 0u64;
let mut r_130: u8 = 0u8;
let mut v_131: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: u8 = 0u8;
let mut t_135: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut r_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_143: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_144: u8 = 0u8;
let mut v_145: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_146: u8 = 0u8;
let mut v_147: u64 = 0u64;
let mut r_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: u8 = 0u8;
let mut t_151: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<String> = Arc::new(String::new());
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut r_157: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_158: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_159: u8 = 0u8;
let mut r_160: u8 = 0u8;
let mut v_161: u64 = 0u64;
let mut r_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut r_170: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_171: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_0 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_1 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_2 = a1.f_0.f_0.clone();
t_3 = __nm_cat(t_1, &*{t_2});
t_4 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef();
t_5 = __nm_cat(t_3, &*{t_4});
t_6 = a1.f_0.f_0;
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = { let mut __t = t_0; let __v = t_7; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
r_171 = k_std_array_concat_2da9cacc_u(a2, t_8);
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_11 = k_std_map_has_cccebae6_u(t_10, v_9.f_0, a1.f_0.clone());
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_14 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_15 = a1.f_0.f_0.clone();
t_16 = __nm_cat(t_14, &*{t_15});
t_17 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef();
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = a1.f_0.f_0.clone();
t_20 = __nm_cat(t_18, &*{t_19});
r_21 = { let mut __t = t_13; let __v = t_20; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_21 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
t_22 = k_std_array_concat_2da9cacc_u(a2, r_21);
{ let __nm_s = a1.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
t_23 = k_strata_kernel_ledger_scope_text_dc8db58d(a1.f_6.clone());
t_24 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef();
t_25 = __nm_seq(&*{t_23}, &*{t_24});
t_26 = ((t_25) ^ (1u8));
if (t_26) != 0 {
t_27 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_28 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_29 = a1.f_0.f_0.clone();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d();
t_32 = __nm_cat(t_30, &*{t_31});
r_33 = { let mut __t = t_27; let __v = t_32; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_33 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_49 = r_33;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_34 = __f0;
{ let __nm_s = v_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_35 = __f0;
r_48 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_36 = __f0;
t_37 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_38 = k_std_map_has_b0354769_u(t_37, v_9.f_1, v_36.clone());
t_39 = ((t_38) ^ (1u8));
if (t_39) != 0 {
t_40 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_41 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_42 = a1.f_0.f_0.clone();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f();
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = __nm_cat(t_45, &*{v_36.f_0});
r_47 = { let mut __t = t_40; let __v = t_46; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_47 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_48 = r_47;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_48;
}
_ => {
__nm_trap();
}
}
}
t_50 = k_std_array_concat_2da9cacc_u(t_22, r_49);
t_51 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_52 = k_strata_kernel_ledger_scope_text_dc8db58d(a1.f_6);
t_53 = __nm_bofu(((__nm_sblen(&*{t_52})) as u128));
t_54 = __nm_blt(t_51, t_53);
if (t_54) != 0 {
t_55 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_56 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_57 = a1.f_0.f_0.clone();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_62 = __nm_bdec(t_61);
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611();
t_65 = __nm_cat(t_63, &*{t_64});
r_66 = { let mut __t = t_55; let __v = t_65; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_66 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
t_67 = k_std_array_concat_2da9cacc_u(t_50, r_66);
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_87 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_68 = __f0.clone();
{ let __nm_s = a1.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_86 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_69 = __f0.clone();
t_70 = (((v_69.f_0.clone()) < (v_68.f_0.clone())) as u8);
if (t_70) != 0 {
t_71 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_72 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_73 = a1.f_0.f_0.clone();
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_bofs(((v_68.f_0) as i128));
t_78 = __nm_bdec(t_77);
t_79 = __nm_cat(t_76, &*{t_78});
t_80 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = __nm_bofs(((v_69.f_0) as i128));
t_83 = __nm_bdec(t_82);
t_84 = __nm_cat(t_81, &*{t_83});
r_85 = { let mut __t = t_71; let __v = t_84; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_85 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_86 = r_85;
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
t_88 = k_std_array_concat_2da9cacc_u(t_67, r_87);
{ let __nm_s = a1.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_107 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_89 = __f0.clone();
t_90 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_91 = __nm_bofs(((t_90) as i128));
t_92 = __nm_bofs(((v_89.f_0.clone()) as i128));
t_93 = k_std_int_abs_033b994f(t_92);
t_94 = __nm_blt(t_91, t_93);
if (t_94) != 0 {
t_95 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_96 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_97 = a1.f_0.f_0.clone();
t_98 = __nm_cat(t_96, &*{t_97});
t_99 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c();
t_100 = __nm_cat(t_98, &*{t_99});
t_101 = __nm_bofs(((v_89.f_0) as i128));
t_102 = __nm_bdec(t_101);
t_103 = __nm_cat(t_100, &*{t_102});
t_104 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06();
t_105 = __nm_cat(t_103, &*{t_104});
r_106 = { let mut __t = t_95; let __v = t_105; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_106 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_126 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_108 = __f0.clone();
t_109 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_110 = __nm_bofs(((t_109) as i128));
t_111 = __nm_bofs(((v_108.f_0.clone()) as i128));
t_112 = k_std_int_abs_033b994f(t_111);
t_113 = __nm_blt(t_110, t_112);
if (t_113) != 0 {
t_114 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_115 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_116 = a1.f_0.f_0.clone();
t_117 = __nm_cat(t_115, &*{t_116});
t_118 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c();
t_119 = __nm_cat(t_117, &*{t_118});
t_120 = __nm_bofs(((v_108.f_0) as i128));
t_121 = __nm_bdec(t_120);
t_122 = __nm_cat(t_119, &*{t_121});
t_123 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06();
t_124 = __nm_cat(t_122, &*{t_123});
r_125 = { let mut __t = t_114; let __v = t_124; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_125 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_126 = r_125;
}
_ => {
__nm_trap();
}
}
}
t_127 = k_std_array_concat_2da9cacc_u(r_107, r_126);
t_128 = k_std_array_concat_2da9cacc_u(t_88, t_127);
{ let __nm_s = a1.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_130 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_129 = __f0.clone();
r_130 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3e83249f::C0 => {
r_132 = 0u8;
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_131 = __f0;
r_132 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_133 = k_std_eq_bool_1051e979_u(r_130, r_132);
t_134 = ((t_133) ^ (1u8));
if (t_134) != 0 {
t_135 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_136 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_137 = a1.f_0.f_0.clone();
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7();
t_140 = __nm_cat(t_138, &*{t_139});
r_141 = { let mut __t = t_135; let __v = t_140; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_141 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
t_142 = k_std_array_concat_2da9cacc_u(t_128, r_141);
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_144 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_143 = __f0;
r_144 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_04403683::C0 => {
r_146 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_145 = __f0;
r_146 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_148 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_147 = __f0.clone();
r_148 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_149 = ((r_146) & (r_148));
t_150 = ((r_144) & (t_149));
if (t_150) != 0 {
t_151 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_152 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_153 = a1.f_0.f_0.clone();
t_154 = __nm_cat(t_152, &*{t_153});
t_155 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28();
t_156 = __nm_cat(t_154, &*{t_155});
r_157 = { let mut __t = t_151; let __v = t_156; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_157 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
t_158 = k_std_array_concat_2da9cacc_u(t_142, r_157);
{ let __nm_s = a1.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_160 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_159 = __f0;
r_160 = v_159;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a1.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_162 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_161 = __f0;
r_162 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_163 = ((r_160) & (r_162));
if (t_163) != 0 {
t_164 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
t_165 = k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440();
t_166 = a1.f_0.f_0;
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4();
t_169 = __nm_cat(t_167, &*{t_168});
r_170 = { let mut __t = t_164; let __v = t_169; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_170 = k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815();
}
r_171 = k_std_array_concat_2da9cacc_u(t_158, r_170);
}
_ => {
__nm_trap();
}
}
}
return r_171;
}

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06__nm_init() -> Arc<String> {
return Arc::new(String::from(" is outside the range of an amount"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06() -> Arc<String> { __nm_konst(10214970950951384964u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06", k_strata_kernel_ledger_limit_problems_6737f82c_u_k0e346b06__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7__nm_init() -> Arc<String> {
return Arc::new(String::from(": a cap per period needs its period, and a period its cap"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7() -> Arc<String> { __nm_konst(7799200344119036519u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7", k_strata_kernel_ledger_limit_problems_6737f82c_u_k16864bd7__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown ledger unit "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef() -> Arc<String> { __nm_konst(13499409306322731682u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef", k_strata_kernel_ledger_limit_problems_6737f82c_u_k62bb4bef__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef() -> Arc<String> { __nm_konst(7544409534597481358u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef", k_strata_kernel_ledger_limit_problems_6737f82c_u_k776ba0ef__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611__nm_init() -> Arc<String> {
return Arc::new(String::from(" bytes"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611() -> Arc<String> { __nm_konst(2383443044523008255u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611", k_strata_kernel_ledger_limit_problems_6737f82c_u_k7b83b611__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0__nm_init() -> Arc<String> {
return Arc::new(String::from(": a scope is at most "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0() -> Arc<String> { __nm_konst(9056332880715316418u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0", k_strata_kernel_ledger_limit_problems_6737f82c_u_k9d8b2bb0__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830__nm_init() -> Arc<String> {
return Arc::new(String::from(" is above the cap "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830() -> Arc<String> { __nm_konst(9146443709182724408u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830", k_strata_kernel_ledger_limit_problems_6737f82c_u_k9dab3830__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c() -> Arc<String> { __nm_konst(12903551104322025865u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c", k_strata_kernel_ledger_limit_problems_6737f82c_u_kb8af062c__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815() -> Arc<Vec<Arc<String>>> { __nm_konst(14569683324395049798u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815", k_strata_kernel_ledger_limit_problems_6737f82c_u_kcdcf1815__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f__nm_init() -> Arc<String> {
return Arc::new(String::from(": the floor "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f() -> Arc<String> { __nm_konst(14301356584349884102u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f", k_strata_kernel_ledger_limit_problems_6737f82c_u_kda16d31f__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a limit of a unit names no scope"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d() -> Arc<String> { __nm_konst(13451586298790139510u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d", k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9252c5d__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger limit of "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440() -> Arc<String> { __nm_konst(14632539965995963531u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440", k_strata_kernel_ledger_limit_problems_6737f82c_u_ke9d81440__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4__nm_init() -> Arc<String> {
return Arc::new(String::from(": counts additions only, which needs a cap per period (WG-5598)"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4() -> Arc<String> { __nm_konst(11590377560979070698u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4", k_strata_kernel_ledger_limit_problems_6737f82c_u_kecda31e4__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28__nm_init() -> Arc<String> {
return Arc::new(String::from(": sets no limit"));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28() -> Arc<String> { __nm_konst(13705162036145748956u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28", k_strata_kernel_ledger_limit_problems_6737f82c_u_kf7c98f28__nm_init) }

fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown ledger pool "));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f() -> Arc<String> { __nm_konst(235794738688871202u64, "k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f", k_strata_kernel_ledger_limit_problems_6737f82c_u_kff56771f__nm_init) }

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u(mut a0: Tstrata_types_LedgerDeclarations, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerPoolDecl, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
r_14 = a3;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_2 = k_std_map_has_b0354769_u(t_1, a0.f_1.clone(), v_0.clone());
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a();
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = __nm_cat(t_7, &*{v_0.f_0});
t_9 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7();
t_10 = __nm_cat(t_8, &*{t_9});
r_13 = { let mut __t = a3; let __v = t_10; __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
} else {
t_11 = k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18();
t_12 = { let mut __t = t_11; let __v = a1.clone(); __nm_push("strata.kernel.ledger.pool_parent_problems", &mut __t, __v); __t };
r_13 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u(a0.f_1, v_0.clone(), a1, v_0.clone(), t_12, a3);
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

fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a declared pool"));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7() -> Arc<String> { __nm_konst(187767386131735906u64, "k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7", k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k5ba496d7__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger pool "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a() -> Arc<String> { __nm_konst(13023615876318843519u64, "k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a", k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k6013da2a__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18__nm_init() -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
return Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18() -> Arc<Vec<Tstrata_types_LedgerPoolName>> { __nm_konst(15596318747089191485u64, "k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18", k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_k95b7fb18__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d__nm_init() -> Arc<String> {
return Arc::new(String::from(": its parent "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d() -> Arc<String> { __nm_konst(1908492133715818364u64, "k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d", k_strata_kernel_ledger_pool_parent_problem_09f3b9dd_u_kef039b6d__nm_init) }

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u(mut a0: Tstd_Map_19741f96, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerPoolName, mut a3: Tstrata_types_LedgerPoolName, mut a4: Arc<Vec<Tstrata_types_LedgerPoolName>>, mut a5: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>);
let mut t_11: u8 = 0u8;
let mut x_12: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_14: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Big = Big::default();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Big = Big::default();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_31: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Big = Big::default();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Big = Big::default();
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut r_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_48: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_49: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_51: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_52: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut tcp_a0: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut tcp_a1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a2: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a3: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut tcp_a4: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut tcp_a5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
'l_tail: loop {
__nm_tick("strata.kernel.ledger.pool_parent_problems/loop0");
t_0 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a3.clone(), a2.clone());
if (t_0) != 0 {
t_1 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795();
t_2 = __nm_cat(t_1, &*{a2.f_0});
t_3 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469();
t_7 = __nm_cat(t_5, &*{t_6});
r_52 = { let mut __t = a5; let __v = t_7; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
t_10 = { let __c0 = a3.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_11 = k_std_array_any_30dea2ad_u(t_10, a4.clone());
if (t_11) != 0 {
r_51 = a5;
} else {
x_12 = { let mut __t = a4; let __v = a3.clone(); __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
t_13 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_14 = k_std_map_get_9b4ae5b4_u(t_13, a0.clone(), a3);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3b4505b3::C0 => {
t_15 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_16 = __nm_bofu((((x_12.len() as u64)) as u128));
t_17 = __nm_blt(t_15, t_16);
if (t_17) != 0 {
t_18 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795();
t_19 = __nm_cat(t_18, &*{a2.f_0});
t_20 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f();
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = __nm_bofu(((({x_12}.len() as u64)) as u128));
t_23 = __nm_bdec(t_22);
t_24 = __nm_cat(t_21, &*{t_23});
t_25 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_28 = __nm_bdec(t_27);
t_29 = __nm_cat(t_26, &*{t_28});
r_30 = { let mut __t = a5; let __v = t_29; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
r_30 = a5;
}
r_50 = r_30;
}
__nm_Tstd_Option_3b4505b3::C1(__f0) => {
v_31 = __f0;
{ let __nm_s = v_31.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_be921c6a::C0 => {
t_32 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_33 = __nm_bofu((((x_12.len() as u64)) as u128));
t_34 = __nm_blt(t_32, t_33);
if (t_34) != 0 {
t_35 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795();
t_36 = __nm_cat(t_35, &*{a2.f_0});
t_37 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f();
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = __nm_bofu(((({x_12}.len() as u64)) as u128));
t_40 = __nm_bdec(t_39);
t_41 = __nm_cat(t_38, &*{t_40});
t_42 = k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089();
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_ledger_MAX_POOL_DEPTH_c21ea388(0u8);
t_45 = __nm_bdec(t_44);
t_46 = __nm_cat(t_43, &*{t_45});
r_47 = { let mut __t = a5; let __v = t_46; __nm_push("strata.kernel.ledger.pool_parent_problems/loop0", &mut __t, __v); __t };
} else {
r_47 = a5;
}
r_49 = r_47;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_48 = __f0;
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = a2;
tcp_a3 = v_48;
tcp_a4 = x_12;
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
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
r_51 = r_50;
}
r_52 = r_51;
}
return r_52;
}
}

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f__nm_init() -> Arc<String> {
return Arc::new(String::from(": account-depth: "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f() -> Arc<String> { __nm_konst(17669917651373381970u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k382d4b1f__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469__nm_init() -> Arc<String> {
return Arc::new(String::from(" would make the pool its own ancestor"));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469() -> Arc<String> { __nm_konst(12488558340515777713u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k6e1b8469__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f__nm_init() -> Arc<String> {
return Arc::new(String::from(": account-cycle: the parent "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f() -> Arc<String> { __nm_konst(9774872016907620168u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_k99c7ff5f__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger pool "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795() -> Arc<String> { __nm_konst(3256754770600341588u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka5a96795__nm_init) }

fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089__nm_init() -> Arc<String> {
return Arc::new(String::from(" pools in a chain of parents is more than the maximum of "));
}

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089() -> Arc<String> { __nm_konst(10592252732662774496u64, "k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089", k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_ka6824089__nm_init) }

pub fn k_strata_kernel_ledger_pool_parent_problem_382cd8eb_u_l_8(mut cp_9: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> u8 {
return k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a0, cp_9);
}

pub fn k_strata_kernel_ledger_scope_text_dc8db58d(mut a0: Tstd_Option_19a690c6) -> Arc<String> {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_1: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_1 = k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0;
r_1 = v_0.f_0;
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3() -> Arc<String> { __nm_konst(5805321802052988745u64, "k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3", k_strata_kernel_ledger_scope_text_dc8db58d_k2978d2f3__nm_init) }

pub fn k_strata_kernel_object_meta_problems_6349296e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut x_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_15: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut v_21: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_22: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_32: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut v_41: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut v_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_44: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut v_53: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_54: u8 = 0u8;
let mut t_55: u8 = 0u8;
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
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_73: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_75: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut r_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_77: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_79: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_80: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut v_86: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_87: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_88: u8 = 0u8;
let mut t_89: u8 = 0u8;
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut r_95: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_96: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_97: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_98: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_101: u8 = 0u8;
let mut t_102: u8 = 0u8;
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<String> = Arc::new(String::new());
let mut r_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_109: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut v_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_113: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_114: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_map_values_0e7cc881(a0.f_1.clone());
t_1 = a1;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.object_meta.problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = t_2.f_0.f_0.clone();
t_7 = k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46();
x_8 = __nm_cat(t_6, &*{t_7});
{ let __nm_s = t_2.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_33 = t_1;
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_9 = __f0.clone();
t_10 = (((v_9.f_0) == (0u32)) as u8);
if (t_10) != 0 {
t_11 = k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0();
t_12 = __nm_cat(x_8.clone(), &*{t_11});
r_13 = { let mut __t = t_1; let __v = t_12; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_13 = t_1;
}
x_14 = r_13;
{ let __nm_s = v_9.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_RetentionStart::C0 => {
r_32 = x_14;
}
__nm_Tstrata_types_RetentionStart::C1 => {
r_32 = x_14;
}
__nm_Tstrata_types_RetentionStart::C2(__f0) => {
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_17 = k_std_map_get_57f6cd71_u(t_16, t_2.f_2.clone(), v_15.clone());
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_18 = k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d();
t_19 = __nm_cat(x_8.clone(), &*{t_18});
t_20 = __nm_cat(t_19, &*{v_15.f_0});
r_31 = { let mut __t = x_14; let __v = t_20; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_21 = __f0;
t_22 = k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180();
t_23 = k_strata_types_FieldType_eq_ed28b960_u(v_21.f_2, t_22);
t_24 = ((t_23) ^ (1u8));
if (t_24) != 0 {
t_25 = k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f();
t_26 = __nm_cat(x_8.clone(), &*{t_25});
t_27 = __nm_cat(t_26, &*{v_15.f_0});
t_28 = k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c();
t_29 = __nm_cat(t_27, &*{t_28});
r_30 = { let mut __t = x_14; let __v = t_29; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_30 = x_14;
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
r_33 = r_32;
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
t_35 = k_std_map_values_e3472a93(t_2.f_2.clone());
t_36 = x_34;
t_38 = 0u64;
t_39 = (t_35.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.object_meta.problems");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_35[__nm_ix(t_38)].clone();
{ let __nm_s = t_37.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_73 = t_36;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_41 = __f0;
{ let __nm_s = v_41.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DataSubject::C0 => {
r_72 = t_36;
}
__nm_Tstrata_types_DataSubject::C1(__f0) => {
v_42 = __f0;
t_43 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_57f6cd71_u(t_43, t_2.f_2.clone(), v_42.clone());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_45 = t_2.f_0.f_0.clone();
t_46 = k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = t_37.f_0.f_0;
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be();
t_51 = __nm_cat(t_49, &*{t_50});
t_52 = __nm_cat(t_51, &*{v_42.f_0});
r_71 = { let mut __t = t_36; let __v = t_52; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_53 = __f0;
t_54 = k_strata_kernel_object_meta_subject_holds__18503fb4(v_53.f_2.clone());
t_55 = ((t_54) ^ (1u8));
if (t_55) != 0 {
t_56 = t_2.f_0.f_0.clone();
t_57 = k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = t_37.f_0.f_0;
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{v_42.f_0});
t_64 = k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = k_strata_kernel_types_FieldType_name_f8696b0f(v_53.f_2);
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b();
t_69 = __nm_cat(t_67, &*{t_68});
r_70 = { let mut __t = t_36; let __v = t_69; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_70 = t_36;
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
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
t_36 = r_73;
t_38 = (t_38).wrapping_add(1u64);
}
x_74 = t_36;
{ let __nm_s = t_2.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e79a6ca2::C0 => {
r_76 = x_74;
}
__nm_Tstd_Option_e79a6ca2::C1(__f0) => {
v_75 = __f0.clone();
r_76 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u(a0.clone(), t_2.clone(), v_75, x_74);
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
{ let __nm_s = t_2.f_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_97 = x_77;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_78 = __f0.clone();
t_79 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_80 = k_std_map_get_57f6cd71_u(t_79, t_2.f_2.clone(), v_78.clone());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_81 = k_strata_kernel_object_meta_problems_6349296e_u_k17360e82();
t_82 = __nm_cat(x_8.clone(), &*{t_81});
t_83 = __nm_cat(t_82, &*{v_78.f_0});
t_84 = k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d();
t_85 = __nm_cat(t_83, &*{t_84});
r_96 = { let mut __t = x_77; let __v = t_85; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_86 = __f0;
t_87 = k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7();
t_88 = k_strata_types_FieldType_eq_ed28b960_u(v_86.f_2, t_87);
t_89 = ((t_88) ^ (1u8));
if (t_89) != 0 {
t_90 = k_strata_kernel_object_meta_problems_6349296e_u_k17360e82();
t_91 = __nm_cat(x_8.clone(), &*{t_90});
t_92 = __nm_cat(t_91, &*{v_78.f_0});
t_93 = k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98();
t_94 = __nm_cat(t_92, &*{t_93});
r_95 = { let mut __t = x_77; let __v = t_94; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_95 = x_77;
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
x_98 = r_97;
{ let __nm_s = t_2.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_114 = x_98;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_99 = __f0;
t_100 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_101 = k_std_map_has_e02d1ba1_u(t_100, t_2.f_2, v_99.clone());
t_102 = ((t_101) ^ (1u8));
if (t_102) != 0 {
t_103 = k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999();
t_104 = __nm_cat(x_8.clone(), &*{t_103});
t_105 = __nm_cat(t_104, &*{v_99.f_0});
t_106 = k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d();
t_107 = __nm_cat(t_105, &*{t_106});
r_108 = { let mut __t = x_98; let __v = t_107; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
} else {
r_108 = x_98;
}
x_109 = r_108;
{ let __nm_s = t_2.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
t_110 = k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d();
t_111 = __nm_cat(x_8, &*{t_110});
r_113 = { let mut __t = x_109; let __v = t_111; __nm_push("strata.kernel.object_meta.problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_112 = __f0;
r_113 = x_109;
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_114;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0__nm_init() -> Arc<String> {
return Arc::new(String::from("retention is at least one day"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0() -> Arc<String> { __nm_konst(1454950408536897321u64, "k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0", k_strata_kernel_object_meta_problems_6349296e_u_k0ee0d3c0__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k17360e82__nm_init() -> Arc<String> {
return Arc::new(String::from("language field "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k17360e82() -> Arc<String> { __nm_konst(493483977061169071u64, "k_strata_kernel_object_meta_problems_6349296e_u_k17360e82", k_strata_kernel_object_meta_problems_6349296e_u_k17360e82__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f__nm_init() -> Arc<String> {
return Arc::new(String::from("retention counts from "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f() -> Arc<String> { __nm_konst(11195036324522972692u64, "k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f", k_strata_kernel_object_meta_problems_6349296e_u_k209dfb2f__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be__nm_init() -> Arc<String> {
return Arc::new(String::from(": the subject of its personal data is unknown field "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be() -> Arc<String> { __nm_konst(15380523605692825763u64, "k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be", k_strata_kernel_object_meta_problems_6349296e_u_k2b4ed7be__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999__nm_init() -> Arc<String> {
return Arc::new(String::from("translation group "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999() -> Arc<String> { __nm_konst(7591787527139839428u64, "k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999", k_strata_kernel_object_meta_problems_6349296e_u_k57d8b999__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d() -> Arc<String> { __nm_konst(16065666796700946398u64, "k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d", k_strata_kernel_object_meta_problems_6349296e_u_k5eb30b0d__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0__nm_init() -> Arc<String> {
return Arc::new(String::from(": the subject of its personal data is field "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0() -> Arc<String> { __nm_konst(7759545072263441735u64, "k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0", k_strata_kernel_object_meta_problems_6349296e_u_k6e2d20f0__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180() -> Tstrata_types_FieldType { __nm_konst(15854547254431014470u64, "k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180", k_strata_kernel_object_meta_problems_6349296e_u_k6f96d180__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b__nm_init() -> Arc<String> {
return Arc::new(String::from("; a subject field holds a principal id held as text (or a list of text)"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b() -> Arc<String> { __nm_konst(10303402412341928512u64, "k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b", k_strata_kernel_object_meta_problems_6349296e_u_k73475f1b__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0() -> Arc<String> { __nm_konst(11100172779567305909u64, "k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0", k_strata_kernel_object_meta_problems_6349296e_u_k82d727f0__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C7) };
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7() -> Tstrata_types_FieldType { __nm_konst(2424499515638756575u64, "k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7", k_strata_kernel_object_meta_problems_6349296e_u_k8f889cd7__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46() -> Arc<String> { __nm_konst(13488547894930973029u64, "k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46", k_strata_kernel_object_meta_problems_6349296e_u_k9dd5ba46__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d__nm_init() -> Arc<String> {
return Arc::new(String::from("a translation group needs a language field"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d() -> Arc<String> { __nm_konst(1769851336715617607u64, "k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d", k_strata_kernel_object_meta_problems_6349296e_u_kaa47832d__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a timestamp"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c() -> Arc<String> { __nm_konst(17737729009069033978u64, "k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c", k_strata_kernel_object_meta_problems_6349296e_u_kd0fd3d6c__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not have the language type"));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98() -> Arc<String> { __nm_konst(8422992861119597585u64, "k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98", k_strata_kernel_object_meta_problems_6349296e_u_ke07f6d98__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is a "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26() -> Arc<String> { __nm_konst(13132216075547842842u64, "k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26", k_strata_kernel_object_meta_problems_6349296e_u_ke9342d26__nm_init) }

fn k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d__nm_init() -> Arc<String> {
return Arc::new(String::from("retention counts from unknown field "));
}

pub fn k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d() -> Arc<String> { __nm_konst(7961464925223808361u64, "k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d", k_strata_kernel_object_meta_problems_6349296e_u_kfd47586d__nm_init) }

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeDef, mut a2: Tstrata_types_PublicationDef, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut x_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Arc<String> = Arc::new(String::new());
let mut x_2: Arc<String> = Arc::new(String::new());
let mut x_3: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_5: Arc<String> = Arc::new(String::new());
let mut x_6: Arc<String> = Arc::new(String::new());
let mut x_7: Arc<String> = Arc::new(String::new());
let mut x_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_11: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut x_12: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_13: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut x_14: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_16: u8 = 0u8;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut r_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_23: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_WorkflowDef>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut t_26: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut t_27: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut r_34: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut v_35: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut r_36: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut x_37: Tstd_Option_357aef69 = Tstd_Option_357aef69::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut v_44: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut x_45: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_46: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_47: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_50: u8 = 0u8;
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut r_57: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_58: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_60: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_63: u8 = 0u8;
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut r_70: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_71: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_72: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_76: u8 = 0u8;
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut r_83: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_84: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_85: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_88: u8 = 0u8;
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut r_95: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_96: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_97: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_100: u8 = 0u8;
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut r_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_109: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_110: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_111: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_112: Arc<String> = Arc::new(String::new());
let mut r_113: u8 = 0u8;
let mut v_114: Arc<String> = Arc::new(String::new());
let mut r_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut t_117: u8 = 0u8;
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut r_120: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_121: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_122: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_123: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_124: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut v_130: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_131: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_132: u8 = 0u8;
let mut t_133: u8 = 0u8;
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut r_139: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_140: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_141: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_142: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_143: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_144: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_145: u8 = 0u8;
let mut v_146: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_147: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_148: u8 = 0u8;
let mut t_149: u8 = 0u8;
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut r_153: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_154: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_155: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_156: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_157: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_158: u8 = 0u8;
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut r_164: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_165: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_166: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
x_0 = a1.f_0;
t_1 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e();
x_2 = __nm_cat(x_0.f_0.clone(), &*{t_1});
x_3 = a1.f_2;
x_4 = a2.f_0;
x_5 = a2.f_1;
x_6 = a2.f_2;
x_7 = a2.f_3;
x_8 = a2.f_4;
x_9 = a2.f_5;
x_10 = a2.f_6;
x_11 = a2.f_7;
x_12 = a2.f_8;
x_13 = a0.f_7;
x_14 = a0.f_11;
t_15 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_16 = k_std_map_has_e02d1ba1_u(t_15, x_3.clone(), x_4.clone());
if (t_16) != 0 {
r_22 = a3;
} else {
t_17 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7();
t_18 = __nm_cat(x_2.clone(), &*{t_17});
t_19 = __nm_cat(t_18, &*{x_4.f_0.clone()});
t_20 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5();
t_21 = __nm_cat(t_19, &*{t_20});
r_22 = { let mut __t = a3; let __v = t_21; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
x_23 = r_22;
t_24 = k_std_map_values_c92b1204(x_13.clone());
t_25 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135();
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.object_meta.publication_problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_24[__nm_ix(t_28)].clone();
{ let __nm_s = t_26.clone();
match &*__nm_s.v {
__nm_Tstd_Option_357aef69::C0 => {
t_31 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_27.f_1.clone(), x_0.clone());
t_32 = k_strata_types_FieldId_eq_929a38f5_u(t_27.f_2.clone(), x_4.clone());
t_33 = ((t_31) & (t_32));
if (t_33) != 0 {
r_34 = Tstd_Option_357aef69 { v: Arc::new(__nm_Tstd_Option_357aef69::C1(t_27)) };
} else {
r_34 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135();
}
r_36 = r_34;
}
__nm_Tstd_Option_357aef69::C1(__f0) => {
v_35 = __f0.clone();
r_36 = t_26;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_36;
t_28 = (t_28).wrapping_add(1u64);
}
x_37 = t_26;
{ let __nm_s = x_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_357aef69::C0 => {
t_38 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978();
t_39 = __nm_cat(x_2.clone(), &*{t_38});
t_40 = __nm_cat(t_39, &*{x_0.f_0});
t_41 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2();
t_42 = __nm_cat(t_40, &*{t_41});
t_43 = __nm_cat(t_42, &*{x_4.f_0});
r_110 = { let mut __t = x_23; let __v = t_43; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_357aef69::C1(__f0) => {
v_44 = __f0;
x_45 = k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(v_44.clone());
x_46 = v_44.f_0;
t_47 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_5)) };
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_58 = x_23;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_48 = __f0;
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_std_set_has_d3ea80de_u(t_49, x_45.clone(), v_48.clone());
if (t_50) != 0 {
r_57 = x_23;
} else {
t_51 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_52 = __nm_cat(x_2.clone(), &*{t_51});
t_53 = __nm_cat(t_52, &*{v_48});
t_54 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = __nm_cat(t_55, &*{x_46.f_0.clone()});
r_57 = { let mut __t = x_23; let __v = t_56; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_71 = x_59;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_61 = __f0;
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_std_set_has_d3ea80de_u(t_62, x_45.clone(), v_61.clone());
if (t_63) != 0 {
r_70 = x_59;
} else {
t_64 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_65 = __nm_cat(x_2.clone(), &*{t_64});
t_66 = __nm_cat(t_65, &*{v_61});
t_67 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = __nm_cat(t_68, &*{x_46.f_0.clone()});
r_70 = { let mut __t = x_59; let __v = t_69; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
t_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_7)) };
{ let __nm_s = t_73;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_84 = x_72;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_74 = __f0;
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = k_std_set_has_d3ea80de_u(t_75, x_45.clone(), v_74.clone());
if (t_76) != 0 {
r_83 = x_72;
} else {
t_77 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_78 = __nm_cat(x_2.clone(), &*{t_77});
t_79 = __nm_cat(t_78, &*{v_74});
t_80 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = __nm_cat(t_81, &*{x_46.f_0.clone()});
r_83 = { let mut __t = x_72; let __v = t_82; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
x_85 = r_84;
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_96 = x_85;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_86 = __f0.clone();
t_87 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_88 = k_std_set_has_d3ea80de_u(t_87, x_45.clone(), v_86.clone());
if (t_88) != 0 {
r_95 = x_85;
} else {
t_89 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_90 = __nm_cat(x_2.clone(), &*{t_89});
t_91 = __nm_cat(t_90, &*{v_86});
t_92 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = __nm_cat(t_93, &*{x_46.f_0.clone()});
r_95 = { let mut __t = x_85; let __v = t_94; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_96 = r_95;
}
_ => {
__nm_trap();
}
}
}
x_97 = r_96;
{ let __nm_s = x_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_108 = x_97;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_98 = __f0.clone();
t_99 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_100 = k_std_set_has_d3ea80de_u(t_99, x_45, v_98.clone());
if (t_100) != 0 {
r_107 = x_97;
} else {
t_101 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff();
t_102 = __nm_cat(x_2.clone(), &*{t_101});
t_103 = __nm_cat(t_102, &*{v_98});
t_104 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a();
t_105 = __nm_cat(t_103, &*{t_104});
t_106 = __nm_cat(t_105, &*{x_46.f_0});
r_107 = { let mut __t = x_97; let __v = t_106; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_108 = r_107;
}
_ => {
__nm_trap();
}
}
}
x_109 = r_108;
r_110 = x_109;
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_113 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_112 = __f0;
r_113 = 1u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_115 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_114 = __f0;
r_115 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_116 = (((r_113) == (r_115)) as u8);
t_117 = ((t_116) ^ (1u8));
if (t_117) != 0 {
t_118 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1();
t_119 = __nm_cat(x_2.clone(), &*{t_118});
r_120 = { let mut __t = x_111; let __v = t_119; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
} else {
r_120 = x_111;
}
x_121 = r_120;
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_141 = x_121;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_122 = __f0;
t_123 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_124 = k_std_map_get_57f6cd71_u(t_123, x_3.clone(), v_122.clone());
{ let __nm_s = x_124;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
t_125 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745();
t_126 = __nm_cat(x_2.clone(), &*{t_125});
t_127 = __nm_cat(t_126, &*{v_122.f_0});
t_128 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5();
t_129 = __nm_cat(t_127, &*{t_128});
r_140 = { let mut __t = x_121; let __v = t_129; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_130 = __f0;
t_131 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17();
t_132 = k_strata_types_FieldType_eq_ed28b960_u(v_130.f_2, t_131);
t_133 = ((t_132) ^ (1u8));
if (t_133) != 0 {
t_134 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745();
t_135 = __nm_cat(x_2.clone(), &*{t_134});
t_136 = __nm_cat(t_135, &*{v_122.f_0});
t_137 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f();
t_138 = __nm_cat(t_136, &*{t_137});
r_139 = { let mut __t = x_121; let __v = t_138; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
} else {
r_139 = x_121;
}
r_140 = r_139;
}
_ => {
__nm_trap();
}
}
}
r_141 = r_140;
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_95a49c0d::C0 => {
r_154 = x_142;
}
__nm_Tstd_Option_95a49c0d::C1(__f0) => {
v_143 = __f0;
t_144 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_145 = k_std_map_has_7cb01060_u(t_144, x_13, v_143.clone());
{ let __nm_s = x_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_148 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_146 = __f0;
t_147 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_148 = k_std_map_has_c4ce051a_u(t_147, v_146, v_143.clone());
}
_ => {
__nm_trap();
}
}
}
t_149 = ((t_145) | (r_148));
if (t_149) != 0 {
r_153 = x_142;
} else {
t_150 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486();
t_151 = __nm_cat(x_2.clone(), &*{t_150});
t_152 = __nm_cat(t_151, &*{v_143.f_0});
r_153 = { let mut __t = x_142; let __v = t_152; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_154 = r_153;
}
_ => {
__nm_trap();
}
}
}
x_155 = r_154;
{ let __nm_s = x_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_165 = x_155;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_156 = __f0;
t_157 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_158 = k_std_map_has_e02d1ba1_u(t_157, x_3, v_156.clone());
if (t_158) != 0 {
r_164 = x_155;
} else {
t_159 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8();
t_160 = __nm_cat(x_2, &*{t_159});
t_161 = __nm_cat(t_160, &*{v_156.f_0});
t_162 = k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5();
t_163 = __nm_cat(t_161, &*{t_162});
r_164 = { let mut __t = x_155; let __v = t_163; __nm_push("strata.kernel.object_meta.publication_problems", &mut __t, __v); __t };
}
r_165 = r_164;
}
_ => {
__nm_trap();
}
}
}
x_166 = r_165;
return x_166;
}

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a timestamp"));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f() -> Arc<String> { __nm_konst(1336984466804656132u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k1039527f__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745__nm_init() -> Arc<String> {
return Arc::new(String::from(": time field "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745() -> Arc<String> { __nm_konst(5308282550730550987u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k279a5745__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135__nm_init() -> Tstd_Option_357aef69 {
return Tstd_Option_357aef69 { v: Arc::new(__nm_Tstd_Option_357aef69::C0) };
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135() -> Tstd_Option_357aef69 { __nm_konst(11685333477780871489u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k3375f135__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17__nm_init() -> Tstrata_types_FieldType {
return Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C3) };
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17() -> Tstrata_types_FieldType { __nm_konst(15023582005057335657u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k45fcad17__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown review workflow "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486() -> Arc<String> { __nm_konst(15930238445040814125u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k484e6486__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a field"));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5() -> Arc<String> { __nm_konst(7361817837446821212u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k4c1f1ac5__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1__nm_init() -> Arc<String> {
return Arc::new(String::from(": in-review and approved are declared together, or not at all"));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1() -> Arc<String> { __nm_konst(5350512373981269434u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k61cf5da1__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2__nm_init() -> Arc<String> {
return Arc::new(String::from(" runs on the state field "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2() -> Arc<String> { __nm_konst(375178887715735763u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k6a8de0a2__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e__nm_init() -> Arc<String> {
return Arc::new(String::from(": publication"));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e() -> Arc<String> { __nm_konst(3272752148701466579u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k77514a3e__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7__nm_init() -> Arc<String> {
return Arc::new(String::from(": state field "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7() -> Arc<String> { __nm_konst(12779404549623260479u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_k8a099eb7__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a state of the workflow "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a() -> Arc<String> { __nm_konst(9765438037445878477u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kcf71de4a__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978__nm_init() -> Arc<String> {
return Arc::new(String::from(": no workflow of "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978() -> Arc<String> { __nm_konst(17285639360109358655u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke2131978__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8__nm_init() -> Arc<String> {
return Arc::new(String::from(": review run field "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8() -> Arc<String> { __nm_konst(12112565100443438072u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_ke22107c8__nm_init) }

fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff() -> Arc<String> { __nm_konst(11197110088769328184u64, "k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff", k_strata_kernel_object_meta_publication_pr_cf9f5f63_u_kf61a8bff__nm_init) }

pub fn k_strata_kernel_object_meta_subject_holds__18503fb4(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_5: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_6: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_7: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
let mut v_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: u64 = 0u64;
let mut v_12: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_0 = __f0;
v_1 = __f1;
r_13 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_3 = __f0;
v_4 = __f1;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_5 = __f0;
r_9 = 0u8;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_6 = __f0;
v_7 = __f1;
v_8 = __f2;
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
v_10 = __f0;
v_11 = __f1;
v_12 = __f2;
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
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C4 => {
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C5 => {
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_73 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
t_9 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_9; let __v = v_8; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_10 = __f0;
r_73 = v_10;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_11 = __f0;
r_73 = v_11;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
t_15 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_16 = { let mut __t = t_15; let __v = v_13; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_16; let __v = v_14; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_17 = __f0;
v_18 = __f1;
t_19 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_20 = { let mut __t = t_19; let __v = v_17; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_20; let __v = v_18; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_21 = __f0;
t_22 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_22; let __v = v_21; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_23 = __f0;
t_24 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_24; let __v = v_23; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_25 = __f0;
t_26 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_26; let __v = v_25; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
t_29 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_30 = { let mut __t = t_29; let __v = v_27; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_30; let __v = v_28; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_31 = __f0;
v_32 = __f1;
t_33 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_34 = { let mut __t = t_33; let __v = v_31; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_34; let __v = v_32; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_35 = __f0;
t_36 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_36; let __v = v_35; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_37 = __f0;
t_38 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_38; let __v = v_37; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_39 = __f0;
t_40 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_40; let __v = v_39; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_41 = __f0;
v_42 = __f1;
v_43 = __f2;
v_44 = __f3;
t_45 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_46 = { let mut __t = t_45; let __v = v_41; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_47 = { let mut __t = t_46; let __v = v_42; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_48 = { let mut __t = t_47; let __v = v_43; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_48; let __v = v_44; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_49 = __f0;
v_50 = __f1;
v_51 = __f2;
t_52 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_53 = { let mut __t = t_52; let __v = v_49; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
t_54 = { let mut __t = t_53; let __v = v_50; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_54; let __v = v_51; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_59 = { let mut __t = t_58; let __v = v_56; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_59; let __v = v_57; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
t_62 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_63 = { let mut __t = t_62; let __v = v_60; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_63; let __v = v_61; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
t_66 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_66; let __v = v_65; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_67 = __f0;
v_68 = __f1;
t_69 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
t_70 = { let mut __t = t_69; let __v = v_67; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
r_73 = { let mut __t = t_70; let __v = v_68; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_71 = __f0;
t_72 = k_strata_kernel_operations_children_211c9cc2_k443418cd();
r_73 = { let mut __t = t_72; let __v = v_71; __nm_push("strata.kernel.operations.children", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
return r_73;
}

fn k_strata_kernel_operations_children_211c9cc2_k443418cd__nm_init() -> Arc<Vec<Tstrata_types_Expr>> {
return Arc::new(Vec::<Tstrata_types_Expr>::new());
}

pub fn k_strata_kernel_operations_children_211c9cc2_k443418cd() -> Arc<Vec<Tstrata_types_Expr>> { __nm_konst(15797282383896170669u64, "k_strata_kernel_operations_children_211c9cc2_k443418cd", k_strata_kernel_operations_children_211c9cc2_k443418cd__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InvitationDef>> {
let mut v_0: Tstd_Map_ba2d27d0 = Tstd_Map_ba2d27d0::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_InvitationDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e14a480e::C0 => {
r_1 = k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4();
}
__nm_Tstd_Option_e14a480e::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_991a66a1(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4__nm_init() -> Arc<Vec<Tstrata_types_InvitationDef>> {
return Arc::new(Vec::<Tstrata_types_InvitationDef>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4() -> Arc<Vec<Tstrata_types_InvitationDef>> { __nm_konst(15949588947191062528u64, "k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4", k_strata_kernel_schema_TenantSchema_all_in_f85f0ee1_kcbee17d4__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_TeamDef>> {
let mut v_0: Tstd_Map_190c4ff7 = Tstd_Map_190c4ff7::__nm_zero();
let mut r_1: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c530722e::C0 => {
r_1 = k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093();
}
__nm_Tstd_Option_c530722e::C1(__f0) => {
v_0 = __f0;
r_1 = k_std_map_values_372d457e(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093__nm_init() -> Arc<Vec<Tstrata_types_TeamDef>> {
return Arc::new(Vec::<Tstrata_types_TeamDef>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093() -> Arc<Vec<Tstrata_types_TeamDef>> { __nm_konst(1561432449222619101u64, "k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093", k_strata_kernel_schema_TenantSchema_all_te_331d645c_k6353c093__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df__nm_init() -> Arc<String> {
return Arc::new(String::from(" itself depends on a section"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df() -> Arc<String> { __nm_konst(1608698661366272256u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k074175df__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2__nm_init() -> Arc<String> {
return Arc::new(String::from(": query has no parameter "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2() -> Arc<String> { __nm_konst(16448127681076205411u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0a3e7bc2__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1__nm_init() -> Tstd_Option_2433a560 {
return Tstd_Option_2433a560 { v: Arc::new(__nm_Tstd_Option_2433a560::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1() -> Tstd_Option_2433a560 { __nm_konst(587809441545413916u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0c13e0f1__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2__nm_init() -> Arc<String> {
return Arc::new(String::from(": constraint is "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2() -> Arc<String> { __nm_konst(7181485937682268001u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k0ed23db2__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9__nm_init() -> Arc<String> {
return Arc::new(String::from(" names "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9() -> Arc<String> { __nm_konst(16125402998519600995u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k16c33bd9__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e__nm_init() -> Arc<String> {
return Arc::new(String::from(": order: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e() -> Arc<String> { __nm_konst(14618077454766923447u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1a5ac92e__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371() -> Arc<String> { __nm_konst(9454993909562968482u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1b472371__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a state of the workflow "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583() -> Arc<String> { __nm_konst(17918657569903609388u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1c061583__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares a limit outside 1 to "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078() -> Arc<String> { __nm_konst(1001587405058316707u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1d62d078__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205__nm_init() -> Arc<String> {
return Arc::new(String::from(": names no address"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205() -> Arc<String> { __nm_konst(10362583312696476589u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1dee2205__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a__nm_init() -> Arc<String> {
return Arc::new(String::from(" has "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a() -> Arc<String> { __nm_konst(14565831198195249654u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k1ee72d7a__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153__nm_init() -> Arc<String> {
return Arc::new(String::from("role "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153() -> Arc<String> { __nm_konst(12423693411116243963u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2302a153__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165__nm_init() -> Arc<String> {
return Arc::new(String::from(" orders, limits or aggregates a descendants read, which has its own order and no aggregates"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165() -> Arc<String> { __nm_konst(11744135256450385792u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k23974165__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown object type "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67() -> Arc<String> { __nm_konst(2497794491789524203u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k24523e67__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15__nm_init() -> Arc<String> {
return Arc::new(String::from(": sets "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15() -> Arc<String> { __nm_konst(10626855312600251685u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2609cc15__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb__nm_init() -> Arc<String> {
return Arc::new(String::from(".mark "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb() -> Arc<String> { __nm_konst(11223736889781395752u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2a5adedb__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7__nm_init() -> Arc<String> {
return Arc::new(String::from("invitation "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7() -> Arc<String> { __nm_konst(13186900780187461891u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k2c9eb9c7__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4__nm_init() -> Arc<String> {
return Arc::new(String::from(": set "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4() -> Arc<String> { __nm_konst(7683371240892230301u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k35b42cc4__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1__nm_init() -> Arc<String> {
return Arc::new(String::from(": read: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1() -> Arc<String> { __nm_konst(5220665740247390734u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k37dc8bf1__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0__nm_init() -> Arc<String> {
return Arc::new(String::from(" queries is more than the maximum of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0() -> Arc<String> { __nm_konst(8990994299222710643u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b0a8df0__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea__nm_init() -> Arc<String> {
return Arc::new(String::from("tree: query "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea() -> Arc<String> { __nm_konst(13097095934328473885u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k3b6371ea__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a string field"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf() -> Arc<String> { __nm_konst(9089639636459732828u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k402c6faf__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not single"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b() -> Arc<String> { __nm_konst(13687669288306692519u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k42856c0b__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e__nm_init() -> Arc<String> {
return Arc::new(String::from(" object types is more than the maximum of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e() -> Arc<String> { __nm_konst(14569541222508517812u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k45e5422e__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0__nm_init() -> Tstrata_types_Scope {
return Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0() -> Tstrata_types_Scope { __nm_konst(1013809642476434957u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k46c8c0d0__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe__nm_init() -> Arc<String> {
return Arc::new(String::from("/"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe() -> Arc<String> { __nm_konst(11221936073764727259u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k499930fe__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e() -> Arc<String> { __nm_konst(9682526062249550509u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ad1de5e__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf__nm_init() -> Arc<String> {
return Arc::new(String::from(": section "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf() -> Arc<String> { __nm_konst(18286438292137890708u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ce356bf__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9__nm_init() -> Arc<String> {
return Arc::new(String::from(": route "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9() -> Arc<String> { __nm_konst(6416316343684502514u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4fd58ac9__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826__nm_init() -> Arc<String> {
return Arc::new(String::from(" declares a depth outside 1 to "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826() -> Arc<String> { __nm_konst(11610858682848876257u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k4ffef826__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef() -> Arc<String> { __nm_konst(799850538179626359u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k583db8ef__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6() -> Arc<String> { __nm_konst(3036112653082524250u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k592004d6__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86__nm_init() -> Arc<String> {
return Arc::new(String::from(": a list field cannot be unique"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86() -> Arc<String> { __nm_konst(5527492632000231277u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5b0c9a86__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown query "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb() -> Arc<String> { __nm_konst(10529969468446870960u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k5ba3e7fb__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b__nm_init() -> Arc<String> {
return Arc::new(String::from(": action "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b() -> Arc<String> { __nm_konst(14476469090399481586u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k732e000b__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c() -> Arc<String> { __nm_konst(16789184197726799507u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k781c759c__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358__nm_init() -> Arc<String> {
return Arc::new(String::from(": no initial state"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358() -> Arc<String> { __nm_konst(14611213743493997548u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k787e0358__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12__nm_init() -> Arc<String> {
return Arc::new(String::from(": sets unknown field "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12() -> Arc<String> { __nm_konst(7909766138852318953u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k7d8c1d12__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a type with a personal field must declare retention (D-6584)"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d() -> Arc<String> { __nm_konst(8900884072774708256u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k80f7007d__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74__nm_init() -> Arc<String> {
return Arc::new(String::from(" as its root, which it does not declare as a parameter"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74() -> Arc<String> { __nm_konst(15968965246564610665u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8497bf74__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c__nm_init() -> Arc<String> {
return Arc::new(String::from(": a policy on every object cannot read fields"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c() -> Arc<String> { __nm_konst(6656757272534421051u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k874df44c__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78__nm_init() -> Arc<String> {
return Arc::new(String::from(" to a value that is not a string literal: a workflow field takes only a state written as a literal"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78() -> Arc<String> { __nm_konst(14204598072325727916u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k8b964a78__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a__nm_init() -> Arc<String> {
return Arc::new(String::from(": everyone already holds public"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a() -> Arc<String> { __nm_konst(8210281426973829233u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k908fb66a__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb__nm_init() -> Tstd_Option_5cf8fb16 {
return Tstd_Option_5cf8fb16 { v: Arc::new(__nm_Tstd_Option_5cf8fb16::C0) };
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb() -> Tstd_Option_5cf8fb16 { __nm_konst(13680477109775072258u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k90d4b0bb__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959() -> Arc<Vec<Arc<String>>> { __nm_konst(13685032772696188483u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k93431959__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05__nm_init() -> Arc<String> {
return Arc::new(String::from(": permissions of an unknown role"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05() -> Arc<String> { __nm_konst(3366342187999613919u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9356af05__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a string"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444() -> Arc<String> { __nm_konst(4982353963350692736u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k990c0444__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d__nm_init() -> Arc<String> {
return Arc::new(String::from("team "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d() -> Arc<String> { __nm_konst(14779958696227988636u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99457d7d__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045__nm_init() -> Arc<String> {
return Arc::new(String::from(": route must start with /"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045() -> Arc<String> { __nm_konst(7180546359996696049u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k99e8e045__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855__nm_init() -> Arc<String> {
return Arc::new(String::from(": refers to unknown object type "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855() -> Arc<String> { __nm_konst(6655249264573236175u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9ac10855__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717__nm_init() -> Arc<String> {
return Arc::new(String::from(": a capability needs a name"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717() -> Arc<String> { __nm_konst(4051176413072928058u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9c438717__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not fit the resource"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1() -> Arc<String> { __nm_konst(11554882402172741355u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1", k_strata_kernel_schema_TenantSchema_proble_9329b14f_k9fdd3ad1__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc__nm_init() -> Arc<String> {
return Arc::new(String::from(": read is "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc() -> Arc<String> { __nm_konst(8711091822053549111u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka0ebf5fc__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda__nm_init() -> Arc<String> {
return Arc::new(String::from(": the owner role needs no policy"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda() -> Arc<String> { __nm_konst(6753024820043854370u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka4821fda__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c__nm_init() -> Arc<String> {
return Arc::new(String::from(": field "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c() -> Arc<String> { __nm_konst(13162689066715082837u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka733451c__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4__nm_init() -> Arc<String> {
return Arc::new(String::from(": guard: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4() -> Arc<String> { __nm_konst(10234826869927095766u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka77296d4__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference field"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d() -> Arc<String> { __nm_konst(2233625912738489015u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ka814e58d__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31__nm_init() -> Arc<String> {
return Arc::new(String::from(" policies is more than the maximum of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31() -> Arc<String> { __nm_konst(7112813718807418070u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kaf75dd31__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485__nm_init() -> Arc<String> {
return Arc::new(String::from("policy "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485() -> Arc<String> { __nm_konst(10422288577136091494u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kbe8ee485__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a truth value"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1() -> Arc<String> { __nm_konst(142611405203000134u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc2ef1df1__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395__nm_init() -> Arc<String> {
return Arc::new(String::from(", the field of another workflow of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395() -> Arc<String> { __nm_konst(5193144541100362401u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kc849f395__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f() -> Arc<String> { __nm_konst(16323081046073901253u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcb61cc1f__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: query "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8() -> Arc<String> { __nm_konst(14988487102597478365u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kcc9862d8__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown section "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd() -> Arc<String> { __nm_konst(13812289795620715768u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kce8a39dd__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4__nm_init() -> Arc<String> {
return Arc::new(String::from(".join "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4() -> Arc<String> { __nm_konst(2713345263185084614u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd17c4ff4__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568__nm_init() -> Arc<String> {
return Arc::new(String::from("query "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568() -> Arc<String> { __nm_konst(15566236719411589418u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kd7c3c568__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe__nm_init() -> Arc<String> {
return Arc::new(String::from(": a transition may not assign it"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe() -> Arc<String> { __nm_konst(819706072023804166u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke02978fe__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02__nm_init() -> Arc<String> {
return Arc::new(String::from(": filter: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02() -> Arc<String> { __nm_konst(398123854630130905u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke2f57a02__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268__nm_init() -> Arc<String> {
return Arc::new(String::from(": default: "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268() -> Arc<String> { __nm_konst(16258152240701654310u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke3532268__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea__nm_init() -> Arc<String> {
return Arc::new(String::from(": nested lists are not supported"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea() -> Arc<String> { __nm_konst(4790092677695013837u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke542a0ea__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3__nm_init() -> Arc<String> {
return Arc::new(String::from(" is already taken"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3() -> Arc<String> { __nm_konst(4202235917226598839u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke590abf3__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254__nm_init() -> Arc<String> {
return Arc::new(String::from(": permission on unknown object type "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254() -> Arc<String> { __nm_konst(15558708452981202854u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ke6672254__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown field "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989() -> Arc<String> { __nm_konst(6113959479409216800u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989", k_strata_kernel_schema_TenantSchema_proble_9329b14f_ked354989__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b__nm_init() -> Arc<String> {
return Arc::new(String::from(": the owner role holds every permission"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b() -> Arc<String> { __nm_konst(8660409927658809794u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b", k_strata_kernel_schema_TenantSchema_proble_9329b14f_keefcad6b__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3__nm_init() -> Arc<String> {
return Arc::new(String::from("view "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3() -> Arc<String> { __nm_konst(15097112971782133282u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf09345c3__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8__nm_init() -> Arc<String> {
return Arc::new(String::from(" fields, more than the maximum of "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8() -> Arc<String> { __nm_konst(1056939762725470506u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf16268d8__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2__nm_init() -> Arc<String> {
return Arc::new(String::from(" names no action"));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2() -> Arc<String> { __nm_konst(15207850044897553323u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf251ada2__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489__nm_init() -> Arc<String> {
return Arc::new(String::from(": permission on "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489() -> Arc<String> { __nm_konst(7032210704024171352u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kf967e489__nm_init) }

fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f__nm_init() -> Arc<String> {
return Arc::new(String::from(" as its parent field, which is not a single reference to "));
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f() -> Arc<String> { __nm_konst(4199862976329113609u64, "k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f", k_strata_kernel_schema_TenantSchema_proble_9329b14f_kfbbabd5f__nm_init) }

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_1031(mut a0: Tstrata_types_ArgSource) -> u8 {
let mut v_1032: Arc<String> = Arc::new(String::new());
let mut v_1033: Arc<String> = Arc::new(String::new());
let mut v_1034: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1035: Arc<String> = Arc::new(String::new());
let mut v_1036: Arc<String> = Arc::new(String::new());
let mut v_1037: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut r_1038: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArgSource::C0(__f0) => {
v_1032 = __f0;
r_1038 = 0u8;
}
__nm_Tstrata_types_ArgSource::C1(__f0) => {
v_1033 = __f0;
r_1038 = 0u8;
}
__nm_Tstrata_types_ArgSource::C2(__f0) => {
v_1034 = __f0;
r_1038 = 0u8;
}
__nm_Tstrata_types_ArgSource::C3(__f0, __f1) => {
v_1035 = __f0;
v_1036 = __f1;
r_1038 = 1u8;
}
__nm_Tstrata_types_ArgSource::C4(__f0) => {
v_1037 = __f0;
r_1038 = 0u8;
}
__nm_Tstrata_types_ArgSource::C5 => {
r_1038 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_1038;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_323(mut a0: Tstrata_types_FieldDef) -> u8 {
let mut v_324: Tstrata_types_PersonalDeclaration = Tstrata_types_PersonalDeclaration::__nm_zero();
let mut r_325: u8 = 0u8;
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d492c3dc::C0 => {
r_325 = 0u8;
}
__nm_Tstd_Option_d492c3dc::C1(__f0) => {
v_324 = __f0;
r_325 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_325;
}

pub fn k_strata_kernel_schema_TenantSchema_proble_9329b14f_l_683(mut cp_684: Tstrata_types_WorkflowId, mut cp_687: Tstrata_types_ObjectTypeId, mut cp_689: Tstrata_types_FieldId, mut a0: Tstrata_types_WorkflowDef) -> u8 {
let mut t_685: u8 = 0u8;
let mut t_686: u8 = 0u8;
let mut t_688: u8 = 0u8;
let mut t_690: u8 = 0u8;
let mut t_691: u8 = 0u8;
t_685 = k_strata_types_WorkflowId_eq_48098d37_u(a0.f_0, cp_684);
t_686 = ((t_685) ^ (1u8));
t_688 = k_strata_types_ObjectTypeId_eq_ee014195_u(a0.f_1, cp_687);
t_690 = k_strata_types_FieldId_eq_929a38f5_u(a0.f_2, cp_689);
t_691 = ((t_688) & (t_690));
return ((t_686) & (t_691));
}

pub fn k_strata_kernel_schema_WorkflowDef_states_4fe6fe87(mut a0: Tstrata_types_WorkflowDef) -> Tstd_Set_284063f7 {
let mut t_0: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_1: Tstrata_types_WorkflowTransition = Tstrata_types_WorkflowTransition::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = a0.f_3;
t_2 = 0u64;
t_3 = (a0.f_4.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.schema.WorkflowDef.states");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0.f_4[__nm_ix(t_2)].clone();
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_set_insert_9d1a40e7_u(t_6, t_0, t_1.f_1);
t_0 = k_std_set_insert_9d1a40e7_u(t_5, t_7, t_1.f_2);
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_schema_mentions_field_f70e150d(mut a0: Tstrata_types_Expr) -> u8 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u8 = 0u8;
let mut v_5: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut v_8: Arc<String> = Arc::new(String::new());
let mut v_9: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_12: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_13: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut v_15: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut v_24: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_25: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_26: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_28: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_32: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut v_35: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_36: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_37: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_51: u8 = 0u8;
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut v_55: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_57: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: u8 = 0u8;
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut v_64: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_66: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_67: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: u8 = 0u8;
let mut v_70: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_71: u8 = 0u8;
let mut tcp_a0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.schema.mentions_field");
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
t_3 = k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724();
t_4 = k_std_str_starts_with_27c40306_u(v_2, t_3);
r_71 = ((t_4) ^ (1u8));
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_5 = __f0;
v_6 = __f1;
v_7 = __f2;
r_71 = 1u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_8 = __f0;
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_9 = __f0;
r_71 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_10 = __f0;
tcp_a0 = v_10;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_schema_mentions_field_f70e150d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_71 = k_std_array_any_69022441_u(t_12, v_11);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_schema_mentions_field_f70e150d(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_71 = k_std_array_any_69022441_u(t_14, v_13);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_15 = __f0;
v_16 = __f1;
v_17 = __f2;
t_18 = k_strata_kernel_schema_mentions_field_f70e150d(v_16);
t_19 = k_strata_kernel_schema_mentions_field_f70e150d(v_17);
r_71 = ((t_18) | (t_19));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_20 = __f0;
v_21 = __f1;
t_22 = k_strata_kernel_schema_mentions_field_f70e150d(v_20);
t_23 = k_strata_kernel_schema_mentions_field_f70e150d(v_21);
r_71 = ((t_22) | (t_23));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_24 = __f0;
tcp_a0 = v_24;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_25 = __f0;
tcp_a0 = v_25;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_26 = __f0;
tcp_a0 = v_26;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_27 = __f0;
v_28 = __f1;
t_29 = k_strata_kernel_schema_mentions_field_f70e150d(v_27);
t_30 = k_strata_kernel_schema_mentions_field_f70e150d(v_28);
r_71 = ((t_29) | (t_30));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_31 = __f0;
v_32 = __f1;
t_33 = k_strata_kernel_schema_mentions_field_f70e150d(v_31);
t_34 = k_strata_kernel_schema_mentions_field_f70e150d(v_32);
r_71 = ((t_33) | (t_34));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_35 = __f0;
tcp_a0 = v_35;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_36 = __f0;
tcp_a0 = v_36;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_37 = __f0;
tcp_a0 = v_37;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
v_41 = __f3;
t_42 = k_strata_kernel_schema_mentions_field_f70e150d(v_38);
t_43 = k_strata_kernel_schema_mentions_field_f70e150d(v_39);
t_44 = k_strata_kernel_schema_mentions_field_f70e150d(v_40);
t_45 = k_strata_kernel_schema_mentions_field_f70e150d(v_41);
t_46 = ((t_44) | (t_45));
t_47 = ((t_43) | (t_46));
r_71 = ((t_42) | (t_47));
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_48 = __f0;
v_49 = __f1;
v_50 = __f2;
t_51 = k_strata_kernel_schema_mentions_field_f70e150d(v_48);
t_52 = k_strata_kernel_schema_mentions_field_f70e150d(v_49);
t_53 = k_strata_kernel_schema_mentions_field_f70e150d(v_50);
t_54 = ((t_52) | (t_53));
r_71 = ((t_51) | (t_54));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_55 = __f0;
v_56 = __f1;
v_57 = __f2;
t_58 = k_strata_kernel_schema_mentions_field_f70e150d(v_56);
t_59 = k_strata_kernel_schema_mentions_field_f70e150d(v_57);
r_71 = ((t_58) | (t_59));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_60 = __f0;
v_61 = __f1;
t_62 = k_strata_kernel_schema_mentions_field_f70e150d(v_60);
t_63 = k_strata_kernel_schema_mentions_field_f70e150d(v_61);
r_71 = ((t_62) | (t_63));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
tcp_a0 = v_65;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_66 = __f0;
v_67 = __f1;
t_68 = k_strata_kernel_schema_mentions_field_f70e150d(v_66);
t_69 = k_strata_kernel_schema_mentions_field_f70e150d(v_67);
r_71 = ((t_68) | (t_69));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_70 = __f0;
tcp_a0 = v_70;
a0 = tcp_a0;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
return r_71;
}
}

fn k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724() -> Arc<String> { __nm_konst(17258859034742972318u64, "k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724", k_strata_kernel_schema_mentions_field_f70e150d_kbb5a0724__nm_init) }

pub fn k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(mut a0: u8) -> Big {
return Big::S(10000i64);
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Expr) -> Tstd_Option_01f6520e {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_9: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_11: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_12: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut x_13: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_14: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_15: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_22: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_37: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_38: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_39: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f();
t_3 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a();
t_4 = __nm_cat(t_3, &*{a1.f_0});
t_5 = Tstd_Tuple2_72ac6b2c { f_0: t_2, f_1: t_4 };
r_39 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_5)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0;
t_7 = k_std_set_empty_f00da84b();
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = k_std_map_keys_ba6a3fde(a0.f_2);
t_10 = k_std_set_of_array_d69bd383_u(t_8, t_9);
x_11 = Tstrata_kernel_expr_TypeEnv { f_0: v_6.f_2, f_1: t_7, f_2: t_10, f_3: a0.f_1 };
t_12 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_11);
x_13 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a2, t_12);
{ let __nm_s = x_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_14 = __f0;
t_15 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052();
t_16 = k_strata_types_Shape_eq_003b5d33_u(v_14.clone(), t_15);
if (t_16) != 0 {
r_22 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f();
} else {
t_17 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11();
t_18 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436();
t_19 = k_strata_kernel_debug_types_Shape_d236c0b5(v_14);
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = Tstd_Tuple2_72ac6b2c { f_0: t_17, f_1: t_20 };
r_22 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_21)) };
}
r_38 = r_22;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_23 = __f0;
t_24 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050();
t_25 = k_std_str_contains_d3ca5232_u(v_23.clone(), t_24);
if (t_25) != 0 {
t_26 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690();
t_27 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b();
t_28 = __nm_cat(t_27, &*{a1.f_0});
t_29 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5();
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = __nm_cat(t_30, &*{v_23});
t_32 = Tstd_Tuple2_72ac6b2c { f_0: t_26, f_1: t_31 };
r_37 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_32)) };
} else {
t_33 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11();
t_34 = k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489();
t_35 = __nm_cat(t_34, &*{v_23});
t_36 = Tstd_Tuple2_72ac6b2c { f_0: t_33, f_1: t_35 };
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

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b__nm_init() -> Arc<String> {
return Arc::new(String::from("the scope names a field "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b() -> Arc<String> { __nm_konst(14017739942719757051u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k0deb764b__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052__nm_init() -> Tstrata_types_Shape {
return Tstrata_types_Shape { v: Arc::new(__nm_Tstrata_types_Shape::C0) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052() -> Tstrata_types_Shape { __nm_konst(151859409924415991u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k1b1a6052__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not declare: "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5() -> Arc<String> { __nm_konst(703191802335265591u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k21bafde5__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f__nm_init() -> Tstd_Option_01f6520e {
return Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f() -> Tstd_Option_01f6520e { __nm_konst(17061554798312351077u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k57b9905f__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11() -> Tstrata_types_ErrorKind { __nm_konst(1943309046847634114u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k5d112e11__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C28) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690() -> Tstrata_types_ErrorKind { __nm_konst(10235753917351057173u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k6b2af690__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436__nm_init() -> Arc<String> {
return Arc::new(String::from("a scope predicate is a truth value, not "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436() -> Arc<String> { __nm_konst(15710768087015223540u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436", k_strata_kernel_scoped_predicate_problem_cb79191d_u_k9a11b436__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a__nm_init() -> Arc<String> {
return Arc::new(String::from("no object type "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a() -> Arc<String> { __nm_konst(14216401337143419812u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kac85548a__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489__nm_init() -> Arc<String> {
return Arc::new(String::from("the scope: "));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489() -> Arc<String> { __nm_konst(16368470621179999418u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kb362d489__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f() -> Tstrata_types_ErrorKind { __nm_konst(5737526684795204750u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kbe33143f__nm_init) }

fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field"));
}

pub fn k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050() -> Arc<String> { __nm_konst(6956702800675046430u64, "k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050", k_strata_kernel_scoped_predicate_problem_cb79191d_u_kd108e050__nm_init) }

pub fn k_strata_kernel_scoped_problems_a1b41f88_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Arc<Vec<Tstrata_types_ScopedRole>> = Arc::new(Vec::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Big = Big::default();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut t_15: Tstd_Tuple2_ab385f68 = Tstd_Tuple2_ab385f68::__nm_zero();
let mut t_16: Tstd_Tuple2_ab385f68 = Tstd_Tuple2_ab385f68::__nm_zero();
let mut t_17: Tstrata_types_ScopedRole = Tstrata_types_ScopedRole::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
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
let mut x_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut r_37: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut r_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_48: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_49: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut r_53: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_55: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_56: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>>);
let mut t_57: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_58: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>);
let mut t_59: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_60: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple3_5490c036| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>);
let mut t_61: Tstd_Tuple3_5490c036 = Tstd_Tuple3_5490c036::__nm_zero();
let mut t_62: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_63: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>>);
let mut t_64: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_65: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>>);
let mut t_66: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_67: Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple3_5490c036| -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Arc<dyn Fn(Tstd_Tuple3_5490c036) -> Tstd_Ordering>>);
let mut t_68: Tstd_Tuple3_5490c036 = Tstd_Tuple3_5490c036::__nm_zero();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut x_74: Tstd_Tuple2_ab385f68 = Tstd_Tuple2_ab385f68::__nm_zero();
let mut x_75: Tstd_Map_3ac76d80 = Tstd_Map_3ac76d80::__nm_zero();
let mut x_76: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstd_Tuple2_beea50e4>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_79: Tstd_Tuple2_beea50e4 = Tstd_Tuple2_beea50e4::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut t_83: Big = Big::default();
let mut t_84: u8 = 0u8;
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<String> = Arc::new(String::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut r_102: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_103: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_21.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5ecd551b::C0 => {
r_103 = a1;
}
__nm_Tstd_Option_5ecd551b::C1(__f0) => {
v_0 = __f0.clone();
x_1 = __nm_bofu((((v_0.len() as u64)) as u128));
t_2 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0();
t_5 = __nm_bdec(x_1);
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9();
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_kernel_scoped_MAX_SCOPED_ROLES_7f55dc31(0u8);
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(t_8, &*{t_10});
r_12 = { let mut __t = a1; let __v = t_11; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_12 = a1;
}
x_13 = r_12;
t_14 = k_std_map_empty_6e9bd860();
t_15 = Tstd_Tuple2_ab385f68 { f_0: x_13, f_1: t_14 };
t_16 = t_15;
t_18 = 0u64;
t_19 = (v_0.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.scoped.problems");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = v_0[__nm_ix(t_18)].clone();
t_21 = k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f();
t_22 = t_17.f_1.f_0.clone();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d();
t_25 = __nm_cat(t_23, &*{t_24});
t_26 = t_17.f_0.f_0.clone();
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = t_17.f_2.f_0.clone();
x_31 = __nm_cat(t_29, &*{t_30});
t_32 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_33 = k_std_map_has_17017063_u(t_32, a0.f_2.clone(), t_17.f_1.clone());
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
t_35 = k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c();
t_36 = __nm_cat(x_31.clone(), &*{t_35});
r_37 = { let mut __t = t_16.f_0; let __v = t_36; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_37 = t_16.f_0;
}
x_38 = r_37;
t_39 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_40 = k_strata_types_RoleId_eq_72a603d0_u(t_17.f_1.clone(), t_39);
t_41 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_42 = k_strata_types_RoleId_eq_72a603d0_u(t_17.f_1.clone(), t_41);
t_43 = ((t_40) | (t_42));
if (t_43) != 0 {
t_44 = k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba();
t_45 = __nm_cat(x_31.clone(), &*{t_44});
r_46 = { let mut __t = x_38; let __v = t_45; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_46 = x_38;
}
x_47 = r_46;
t_48 = k_strata_kernel_scoped_predicate_problem_cb79191d_u(a0.clone(), t_17.f_2.clone(), t_17.f_3);
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
r_53 = x_47;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_49 = __f0;
t_50 = k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de();
t_51 = __nm_cat(x_31, &*{t_50});
t_52 = __nm_cat(t_51, &*{v_49.f_1});
r_53 = { let mut __t = x_47; let __v = t_52; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
t_55 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_56 = k_std_Tuple3_cmp_10996f90(t_55);
t_57 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_58 = (&*(t_56))(t_57);
t_59 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_60 = (&*(t_58))(t_59);
t_61 = Tstd_Tuple3_5490c036 { f_0: t_17.f_0.clone(), f_1: t_17.f_1.clone(), f_2: t_17.f_2.clone() };
t_62 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_63 = k_std_Tuple3_cmp_10996f90(t_62);
t_64 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_65 = (&*(t_63))(t_64);
t_66 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_67 = (&*(t_65))(t_66);
t_68 = Tstd_Tuple3_5490c036 { f_0: t_17.f_0, f_1: t_17.f_1, f_2: t_17.f_2 };
t_69 = Big::S(0i64);
t_70 = k_std_map_get_or_5107f015_u(t_67, t_16.f_1.clone(), t_68, t_69);
t_71 = Big::S(1i64);
t_72 = __nm_badd(t_70, t_71);
t_73 = k_std_map_insert_4e160822_u(t_60, t_16.f_1, t_61, t_72);
t_16 = Tstd_Tuple2_ab385f68 { f_0: x_54, f_1: t_73 };
t_18 = (t_18).wrapping_add(1u64);
}
x_74 = t_16;
x_75 = x_74.f_1;
x_76 = x_74.f_0;
t_77 = k_std_map_entries_7e78d808(x_75);
t_78 = x_76;
t_80 = 0u64;
t_81 = (t_77.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.scoped.problems");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = t_77[__nm_ix(t_80)].clone();
t_83 = Big::S(1i64);
t_84 = __nm_blt(t_83, t_79.f_1.clone());
if (t_84) != 0 {
t_85 = k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f();
t_86 = t_79.f_0.f_1.clone();
t_87 = __nm_cat(t_85, &*{t_86.f_0});
t_88 = k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = t_79.f_0.f_0.clone();
t_91 = __nm_cat(t_89, &*{t_90.f_0});
t_92 = k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = t_79.f_0.f_2;
t_95 = __nm_cat(t_93, &*{t_94.f_0});
t_96 = k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18();
t_97 = __nm_cat(t_95, &*{t_96});
t_98 = __nm_bdec(t_79.f_1);
t_99 = __nm_cat(t_97, &*{t_98});
t_100 = k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29();
t_101 = __nm_cat(t_99, &*{t_100});
r_102 = { let mut __t = t_78; let __v = t_101; __nm_push("strata.kernel.scoped.problems", &mut __t, __v); __t };
} else {
r_102 = t_78;
}
t_78 = r_102;
t_80 = (t_80).wrapping_add(1u64);
}
r_103 = t_78;
}
_ => {
__nm_trap();
}
}
}
return r_103;
}

fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f__nm_init() -> Arc<String> {
return Arc::new(String::from("scoped role "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f() -> Arc<String> { __nm_konst(17436052673194944179u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f", k_strata_kernel_scoped_problems_a1b41f88_u_k0d1aff5f__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de() -> Arc<String> { __nm_konst(3959273291056804988u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de", k_strata_kernel_scoped_problems_a1b41f88_u_k0d7ed6de__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d() -> Arc<String> { __nm_konst(5258019429374340046u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d", k_strata_kernel_scoped_problems_a1b41f88_u_k11ae878d__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba__nm_init() -> Arc<String> {
return Arc::new(String::from(": the role is not narrowed by a scope"));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba() -> Arc<String> { __nm_konst(10187533014256102161u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba", k_strata_kernel_scoped_problems_a1b41f88_u_k439d24ba__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29__nm_init() -> Arc<String> {
return Arc::new(String::from(" times"));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29() -> Arc<String> { __nm_konst(15676234518647758090u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29", k_strata_kernel_scoped_problems_a1b41f88_u_k537c5a29__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c__nm_init() -> Arc<String> {
return Arc::new(String::from(": unknown role"));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c() -> Arc<String> { __nm_konst(3026168494524707773u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c", k_strata_kernel_scoped_problems_a1b41f88_u_k5647b34c__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18__nm_init() -> Arc<String> {
return Arc::new(String::from(" is assigned "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18() -> Arc<String> { __nm_konst(16836875733721644542u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18", k_strata_kernel_scoped_problems_a1b41f88_u_k6f541b18__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9__nm_init() -> Arc<String> {
return Arc::new(String::from(" scoped role assignments is more than the maximum of "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9() -> Arc<String> { __nm_konst(5063238339480672978u64, "k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9", k_strata_kernel_scoped_problems_a1b41f88_u_k763b13a9__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0() -> Arc<String> { __nm_konst(14431589993830641340u64, "k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0", k_strata_kernel_scoped_problems_a1b41f88_u_kad5d85f0__nm_init) }

fn k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288__nm_init() -> Arc<String> {
return Arc::new(String::from(" on "));
}

pub fn k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288() -> Arc<String> { __nm_konst(15177502420725724422u64, "k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288", k_strata_kernel_scoped_problems_a1b41f88_u_kd0c08288__nm_init) }

pub fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a(mut a0: u8) -> Arc<String> {
return k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6();
}

fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6__nm_init() -> Arc<String> {
return Arc::new(String::from("member_names"));
}

pub fn k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6() -> Arc<String> { __nm_konst(7348296301315742753u64, "k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6", k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a_ka3d941d6__nm_init) }

pub fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(mut a0: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663();
t_1 = k_strata_kernel_settings_MEMBER_NAMES_b8dc7a3a(0u8);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.settings.PLATFORM_SETTINGS", &mut __t, __v); __t };
}

fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663() -> Arc<Vec<Arc<String>>> { __nm_konst(15939319361315318318u64, "k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663", k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f_kacb42663__nm_init) }

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u(mut a0: Arc<String>, mut a1: Tstrata_types_SettingDef, mut a2: Tstrata_types_SettingAllowed, mut a3: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut r_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_19: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut r_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_41: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut r_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_48: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_49: i64 = 0i64;
let mut v_50: i64 = 0i64;
let mut v_51: u8 = 0u8;
let mut v_52: i64 = 0i64;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut v_55: Arc<String> = Arc::new(String::new());
let mut v_56: i64 = 0i64;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut v_59: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_60: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: u8 = 0u8;
let mut t_67: u8 = 0u8;
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: u8 = 0u8;
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Arc<String> = Arc::new(String::new());
let mut t_78: Arc<String> = Arc::new(String::new());
let mut r_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Big = Big::default();
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Big = Big::default();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: u8 = 0u8;
let mut t_95: u8 = 0u8;
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: u8 = 0u8;
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut r_107: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_108: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Big = Big::default();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Arc<String> = Arc::new(String::new());
let mut t_113: Big = Big::default();
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: u8 = 0u8;
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: u8 = 0u8;
let mut t_125: u8 = 0u8;
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: u8 = 0u8;
let mut t_129: u8 = 0u8;
let mut t_130: u8 = 0u8;
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<String> = Arc::new(String::new());
let mut t_133: Arc<String> = Arc::new(String::new());
let mut t_134: Arc<String> = Arc::new(String::new());
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut r_137: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Big = Big::default();
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Arc<String> = Arc::new(String::new());
let mut t_142: Big = Big::default();
let mut t_143: Arc<String> = Arc::new(String::new());
let mut t_144: Arc<String> = Arc::new(String::new());
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: u8 = 0u8;
let mut t_153: u8 = 0u8;
let mut t_154: Arc<String> = Arc::new(String::new());
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: u8 = 0u8;
let mut t_157: u8 = 0u8;
let mut t_158: u8 = 0u8;
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<String> = Arc::new(String::new());
let mut t_162: Arc<String> = Arc::new(String::new());
let mut t_163: Arc<String> = Arc::new(String::new());
let mut t_164: Arc<String> = Arc::new(String::new());
let mut r_165: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_166: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_167: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Arc<String> = Arc::new(String::new());
let mut t_171: u8 = 0u8;
let mut t_172: u8 = 0u8;
let mut t_173: Arc<String> = Arc::new(String::new());
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut r_179: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_180: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingAllowed::C0(__f0) => {
v_0 = __f0;
t_3 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_kernel_settings_allowed_definitio_e1578d48_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
t_4 = k_std_array_any_8ead2542_u(t_3, v_0.clone());
t_5 = ((t_4) ^ (1u8));
if (t_5) != 0 {
t_6 = __nm_bofu((((v_0.len() as u64)) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
if (t_8) != 0 {
t_9 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c();
t_10 = __nm_cat(a0.clone(), &*{t_9});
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
t_17 = a1.f_2.f_0.clone();
t_18 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_17, t_13);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
r_25 = t_12;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_19 = __f0;
t_20 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7();
t_21 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_22 = __nm_cat(v_19.f_1, &*{t_21});
t_23 = __nm_cat(t_20, &*{t_22});
t_24 = __nm_cat(a0.clone(), &*{t_23});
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
t_26 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7();
t_27 = __nm_cat(a0, &*{t_26});
r_48 = { let mut __t = t_12; let __v = t_27; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_28 = __nm_bofu((((v_0.len() as u64)) as u128));
t_29 = Big::S(0i64);
t_30 = __nm_beq(t_28, t_29);
if (t_30) != 0 {
t_31 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c();
t_32 = __nm_cat(a0.clone(), &*{t_31});
r_33 = { let mut __t = a3; let __v = t_32; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_33 = a3;
}
t_34 = r_33;
t_36 = 0u64;
t_37 = (v_0.len() as u64);
'l_L_38: loop {
__nm_tick("strata.kernel.settings.allowed_definition_problems");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = v_0[__nm_ix(t_36)].clone();
t_39 = a1.f_2.f_0.clone();
t_40 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_39, t_35);
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
r_47 = t_34;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_41 = __f0;
t_42 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7();
t_43 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_44 = __nm_cat(v_41.f_1, &*{t_43});
t_45 = __nm_cat(t_42, &*{t_44});
t_46 = __nm_cat(a0.clone(), &*{t_45});
r_47 = { let mut __t = t_34; let __v = t_46; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_34 = r_47;
t_36 = (t_36).wrapping_add(1u64);
}
r_48 = t_34;
}
r_180 = r_48;
}
__nm_Tstrata_types_SettingAllowed::C1(__f0, __f1) => {
v_49 = __f0;
v_50 = __f1;
{ let __nm_s = a1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_61 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_51 = __f0;
r_61 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_52 = __f0;
t_53 = (((v_49) <= (v_52)) as u8);
t_54 = (((v_52) <= (v_50)) as u8);
r_61 = ((t_53) & (t_54));
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_55 = __f0;
r_61 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_56 = __f0;
t_57 = (((v_49) <= (v_56)) as u8);
t_58 = (((v_56) <= (v_50)) as u8);
r_61 = ((t_57) & (t_58));
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_59 = __f0;
r_61 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_60 = __f0;
r_61 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_62 = ((r_61) ^ (1u8));
if (t_62) != 0 {
t_63 = (((v_50) < (v_49)) as u8);
if (t_63) != 0 {
t_64 = a1.f_2.f_0.clone();
t_65 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_66 = __nm_seq(&*{t_64}, &*{t_65});
t_67 = ((t_66) ^ (1u8));
t_68 = a1.f_2.f_0.clone();
t_69 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e();
t_70 = __nm_seq(&*{t_68}, &*{t_69});
t_71 = ((t_70) ^ (1u8));
t_72 = ((t_67) & (t_71));
if (t_72) != 0 {
t_73 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82();
t_74 = a1.f_2.f_0;
t_75 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_76 = __nm_cat(t_74, &*{t_75});
t_77 = __nm_cat(t_73, &*{t_76});
t_78 = __nm_cat(a0.clone(), &*{t_77});
r_79 = { let mut __t = a3; let __v = t_78; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_79 = a3;
}
t_80 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda();
t_81 = __nm_bofs(((v_49) as i128));
t_82 = __nm_bdec(t_81);
t_83 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b();
t_84 = __nm_bofs(((v_50) as i128));
t_85 = __nm_bdec(t_84);
t_86 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = __nm_cat(t_83, &*{t_87});
t_89 = __nm_cat(t_82, &*{t_88});
t_90 = __nm_cat(t_80, &*{t_89});
t_91 = __nm_cat(a0.clone(), &*{t_90});
r_108 = { let mut __t = r_79; let __v = t_91; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_92 = a1.f_2.f_0.clone();
t_93 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_94 = __nm_seq(&*{t_92}, &*{t_93});
t_95 = ((t_94) ^ (1u8));
t_96 = a1.f_2.f_0.clone();
t_97 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e();
t_98 = __nm_seq(&*{t_96}, &*{t_97});
t_99 = ((t_98) ^ (1u8));
t_100 = ((t_95) & (t_99));
if (t_100) != 0 {
t_101 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82();
t_102 = a1.f_2.f_0;
t_103 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_104 = __nm_cat(t_102, &*{t_103});
t_105 = __nm_cat(t_101, &*{t_104});
t_106 = __nm_cat(a0.clone(), &*{t_105});
r_107 = { let mut __t = a3; let __v = t_106; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_107 = a3;
}
r_108 = r_107;
}
t_109 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392();
t_110 = __nm_bofs(((v_49) as i128));
t_111 = __nm_bdec(t_110);
t_112 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11();
t_113 = __nm_bofs(((v_50) as i128));
t_114 = __nm_bdec(t_113);
t_115 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_116 = __nm_cat(t_114, &*{t_115});
t_117 = __nm_cat(t_112, &*{t_116});
t_118 = __nm_cat(t_111, &*{t_117});
t_119 = __nm_cat(t_109, &*{t_118});
t_120 = __nm_cat(a0, &*{t_119});
r_167 = { let mut __t = r_108; let __v = t_120; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_121 = (((v_50) < (v_49)) as u8);
if (t_121) != 0 {
t_122 = a1.f_2.f_0.clone();
t_123 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_124 = __nm_seq(&*{t_122}, &*{t_123});
t_125 = ((t_124) ^ (1u8));
t_126 = a1.f_2.f_0.clone();
t_127 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e();
t_128 = __nm_seq(&*{t_126}, &*{t_127});
t_129 = ((t_128) ^ (1u8));
t_130 = ((t_125) & (t_129));
if (t_130) != 0 {
t_131 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82();
t_132 = a1.f_2.f_0;
t_133 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_134 = __nm_cat(t_132, &*{t_133});
t_135 = __nm_cat(t_131, &*{t_134});
t_136 = __nm_cat(a0.clone(), &*{t_135});
r_137 = { let mut __t = a3; let __v = t_136; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_137 = a3;
}
t_138 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda();
t_139 = __nm_bofs(((v_49) as i128));
t_140 = __nm_bdec(t_139);
t_141 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b();
t_142 = __nm_bofs(((v_50) as i128));
t_143 = __nm_bdec(t_142);
t_144 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_145 = __nm_cat(t_143, &*{t_144});
t_146 = __nm_cat(t_141, &*{t_145});
t_147 = __nm_cat(t_140, &*{t_146});
t_148 = __nm_cat(t_138, &*{t_147});
t_149 = __nm_cat(a0, &*{t_148});
r_166 = { let mut __t = r_137; let __v = t_149; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
t_150 = a1.f_2.f_0.clone();
t_151 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_152 = __nm_seq(&*{t_150}, &*{t_151});
t_153 = ((t_152) ^ (1u8));
t_154 = a1.f_2.f_0.clone();
t_155 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e();
t_156 = __nm_seq(&*{t_154}, &*{t_155});
t_157 = ((t_156) ^ (1u8));
t_158 = ((t_153) & (t_157));
if (t_158) != 0 {
t_159 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82();
t_160 = a1.f_2.f_0;
t_161 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_162 = __nm_cat(t_160, &*{t_161});
t_163 = __nm_cat(t_159, &*{t_162});
t_164 = __nm_cat(a0, &*{t_163});
r_165 = { let mut __t = a3; let __v = t_164; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_165 = a3;
}
r_166 = r_165;
}
r_167 = r_166;
}
r_180 = r_167;
}
__nm_Tstrata_types_SettingAllowed::C2(__f0) => {
v_168 = __f0;
t_169 = a1.f_2.f_0.clone();
t_170 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd();
t_171 = __nm_seq(&*{t_169}, &*{t_170});
t_172 = ((t_171) ^ (1u8));
if (t_172) != 0 {
t_173 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d();
t_174 = a1.f_2.f_0;
t_175 = k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9();
t_176 = __nm_cat(t_174, &*{t_175});
t_177 = __nm_cat(t_173, &*{t_176});
t_178 = __nm_cat(a0, &*{t_177});
r_179 = { let mut __t = a3; let __v = t_178; __nm_push("strata.kernel.settings.allowed_definition_problems", &mut __t, __v); __t };
} else {
r_179 = a3;
}
r_180 = r_179;
}
_ => {
__nm_trap();
}
}
}
return r_180;
}

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d__nm_init() -> Arc<String> {
return Arc::new(String::from(": a reference names a record by a whole number, so its type is i64, not "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d() -> Arc<String> { __nm_konst(14348377078322201541u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d", k_strata_kernel_settings_allowed_definitio_e1578d48_u_k05ae248d__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392__nm_init() -> Arc<String> {
return Arc::new(String::from(": the default is outside the range "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392() -> Arc<String> { __nm_konst(9828214426245699838u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392", k_strata_kernel_settings_allowed_definitio_e1578d48_u_k4266f392__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is more than "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b() -> Arc<String> { __nm_konst(13708263996208053353u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b", k_strata_kernel_settings_allowed_definitio_e1578d48_u_k705f0b5b__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7__nm_init() -> Arc<String> {
return Arc::new(String::from(": allowed value: "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7() -> Arc<String> { __nm_konst(7547802988382917891u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7", k_strata_kernel_settings_allowed_definitio_e1578d48_u_k79c666a7__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82__nm_init() -> Arc<String> {
return Arc::new(String::from(": a range allows whole numbers, not type "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82() -> Arc<String> { __nm_konst(10901247432425163446u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82", k_strata_kernel_settings_allowed_definitio_e1578d48_u_ka7403d82__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd__nm_init() -> Arc<String> {
return Arc::new(String::from("i64"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd() -> Arc<String> { __nm_konst(12223456273090366358u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kbf9584fd__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c__nm_init() -> Arc<String> {
return Arc::new(String::from(": a closed list allows at least one value"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c() -> Arc<String> { __nm_konst(14483303785442553756u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kce61363c__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9__nm_init() -> Arc<String> {
return Arc::new(String::from(" (WG-5600)"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9() -> Arc<String> { __nm_konst(12393780023373721601u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd2227be9__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11() -> Arc<String> { __nm_konst(16605985091344109330u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kd60c1d11__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda__nm_init() -> Arc<String> {
return Arc::new(String::from(": the range is empty: "));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda() -> Arc<String> { __nm_konst(18032495524120310344u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kee0c2fda__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7__nm_init() -> Arc<String> {
return Arc::new(String::from(": the default is not one of the allowed values (WG-5600)"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7() -> Arc<String> { __nm_konst(16363157562171339463u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kf12b46a7__nm_init) }

fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e() -> Arc<String> { __nm_konst(2188761634364732713u64, "k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e", k_strata_kernel_settings_allowed_definitio_e1578d48_u_kfbae3e5e__nm_init) }

pub fn k_strata_kernel_settings_allowed_definitio_e1578d48_u_l_1(mut cp_2: Tstrata_types_SettingDef, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_2.f_3);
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
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_14: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_15: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_16: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut r_17: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
x_0 = a0.f_13;
{ let __nm_s = x_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_3 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_1 = __f0;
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
t_5 = k_strata_kernel_settings_platform_definiti_0b489131(0u8);
t_6 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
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
t_12 = k_strata_types_SettingId_eq_2c123bba_u(t_8.f_0.clone(), a1.clone());
if (t_12) != 0 {
r_13 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(t_8)) };
} else {
r_13 = k_strata_kernel_settings_definition_4873b07d_u_k42c17bab();
}
r_15 = r_13;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_14 = __f0.clone();
r_15 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_15;
t_9 = (t_9).wrapping_add(1u64);
}
r_17 = t_7;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_16 = __f0;
r_17 = Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C1(v_16)) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

fn k_strata_kernel_settings_definition_4873b07d_u_k42c17bab__nm_init() -> Tstd_Option_81423e43 {
return Tstd_Option_81423e43 { v: Arc::new(__nm_Tstd_Option_81423e43::C0) };
}

pub fn k_strata_kernel_settings_definition_4873b07d_u_k42c17bab() -> Tstd_Option_81423e43 { __nm_konst(8298520881665469666u64, "k_strata_kernel_settings_definition_4873b07d_u_k42c17bab", k_strata_kernel_settings_definition_4873b07d_u_k42c17bab__nm_init) }

pub fn k_strata_kernel_settings_definition_proble_17431caa_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>, mut a2: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut v_0: Tstd_Map_ca3cda9c = Tstd_Map_ca3cda9c::__nm_zero();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Big = Big::default();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstd_Tuple2_ce2945c9>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_16: Tstd_Tuple2_ce2945c9 = Tstd_Tuple2_ce2945c9::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut x_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut r_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_31: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_32: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut r_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_39: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_40: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut v_41: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut r_46: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_47: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: u8 = 0u8;
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut r_54: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_55: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_59: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_60: u8 = 0u8;
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut r_63: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_65: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_66: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_67: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_68: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut r_74: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_75: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut v_77: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
let mut r_78: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_79: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_80: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
{ let __nm_s = a0.f_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_80 = a2;
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
v_0 = __f0;
x_1 = k_std_map_size_335da5fe(v_0.clone());
t_2 = k_strata_kernel_limits_MAX_SETTINGS_2869536e(0u8);
t_3 = __nm_blt(t_2, x_1.clone());
if (t_3) != 0 {
t_4 = k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532();
t_5 = __nm_bdec(x_1);
t_6 = k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35();
t_7 = k_strata_kernel_limits_MAX_SETTINGS_2869536e(0u8);
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = __nm_cat(t_5, &*{t_9});
t_11 = __nm_cat(t_4, &*{t_10});
r_12 = { let mut __t = a2; let __v = t_11; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_12 = a2;
}
x_13 = r_12;
t_14 = k_std_map_entries_f6179a58(v_0);
t_15 = x_13;
t_17 = 0u64;
t_18 = (t_14.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.settings.definition_problems_against");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_14[__nm_ix(t_17)].clone();
t_20 = k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18();
t_21 = t_16.f_1.f_0.clone();
x_22 = __nm_cat(t_20, &*{t_21.f_0});
t_23 = t_16.f_1.f_0.clone();
t_24 = k_strata_types_SettingId_eq_2c123bba_u(t_16.f_0.clone(), t_23);
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
t_26 = k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b();
t_27 = t_16.f_0.f_0;
t_28 = __nm_cat(t_26, &*{t_27});
t_29 = __nm_cat(x_22.clone(), &*{t_28});
r_30 = { let mut __t = t_15; let __v = t_29; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_30 = t_15;
}
x_31 = r_30;
t_32 = t_16.f_1.f_4.clone();
t_33 = k_std_set_size_77bcfc52(t_32);
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
if (t_35) != 0 {
t_36 = k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549();
t_37 = __nm_cat(x_22.clone(), &*{t_36});
r_38 = { let mut __t = x_31; let __v = t_37; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_38 = x_31;
}
x_39 = r_38;
t_40 = t_16.f_1.f_5.clone();
{ let __nm_s = t_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a901e80::C0 => {
r_43 = 0u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_41 = __f0;
{ let __nm_s = v_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingLevel::C0 => {
r_42 = 0u8;
}
__nm_Tstrata_types_SettingLevel::C1 => {
r_42 = 0u8;
}
__nm_Tstrata_types_SettingLevel::C2 => {
r_42 = 1u8;
}
__nm_Tstrata_types_SettingLevel::C3 => {
r_42 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
if (r_43) != 0 {
t_44 = k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb();
t_45 = __nm_cat(x_22.clone(), &*{t_44});
r_46 = { let mut __t = x_39; let __v = t_45; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_46 = x_39;
}
x_47 = r_46;
t_48 = t_16.f_1.f_1.clone();
t_49 = k_std_str_trim_f3b21b62(t_48);
t_50 = k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db();
t_51 = __nm_seq(&*{t_49}, &*{t_50});
if (t_51) != 0 {
t_52 = k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf();
t_53 = __nm_cat(x_22.clone(), &*{t_52});
r_54 = { let mut __t = x_47; let __v = t_53; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_54 = x_47;
}
x_55 = r_54;
t_59 = { let __c0 = t_16.f_1.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_settings_definition_proble_17431caa_u_l_56(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_60 = k_std_array_any_2cbde623_u(t_59, a1.clone());
if (t_60) != 0 {
t_61 = k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8();
t_62 = __nm_cat(x_22.clone(), &*{t_61});
r_63 = { let mut __t = x_55; let __v = t_62; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
} else {
r_63 = x_55;
}
x_64 = r_63;
t_65 = t_16.f_1.f_2.clone();
t_66 = t_16.f_1.f_3.clone();
t_67 = k_strata_kernel_settings_type_problem_e4ffa5bd_u(t_65.f_0, t_66);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_01f6520e::C0 => {
r_74 = x_64;
}
__nm_Tstd_Option_01f6520e::C1(__f0) => {
v_68 = __f0;
t_69 = k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913();
t_70 = k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896();
t_71 = __nm_cat(v_68.f_1, &*{t_70});
t_72 = __nm_cat(t_69, &*{t_71});
t_73 = __nm_cat(x_22.clone(), &*{t_72});
r_74 = { let mut __t = x_64; let __v = t_73; __nm_push("strata.kernel.settings.definition_problems_against", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_75 = r_74;
t_76 = t_16.f_1.f_8.clone();
{ let __nm_s = t_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_94b86190::C0 => {
r_78 = x_75;
}
__nm_Tstd_Option_94b86190::C1(__f0) => {
v_77 = __f0;
r_78 = k_strata_kernel_settings_allowed_definitio_e1578d48_u(x_22, t_16.f_1, v_77, x_75);
}
_ => {
__nm_trap();
}
}
}
x_79 = r_78;
t_15 = x_79;
t_17 = (t_17).wrapping_add(1u64);
}
r_80 = t_15;
}
_ => {
__nm_trap();
}
}
}
return r_80;
}

fn k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896__nm_init() -> Arc<String> {
return Arc::new(String::from(" (SET-002)"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896() -> Arc<String> { __nm_konst(1895412725159315170u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896", k_strata_kernel_settings_definition_proble_17431caa_u_k148f2896__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db() -> Arc<String> { __nm_konst(987618793372518133u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db", k_strata_kernel_settings_definition_proble_17431caa_u_k1ed806db__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf__nm_init() -> Arc<String> {
return Arc::new(String::from(": a setting needs a label"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf() -> Arc<String> { __nm_konst(12326813626185627615u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf", k_strata_kernel_settings_definition_proble_17431caa_u_k27a55acf__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913__nm_init() -> Arc<String> {
return Arc::new(String::from(": default: "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913() -> Arc<String> { __nm_konst(3020690252461618187u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913", k_strata_kernel_settings_definition_proble_17431caa_u_k56d93913__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35__nm_init() -> Arc<String> {
return Arc::new(String::from(" settings is more than the maximum of "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35() -> Arc<String> { __nm_konst(14649032797755488509u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35", k_strata_kernel_settings_definition_proble_17431caa_u_k5cecba35__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532__nm_init() -> Arc<String> {
return Arc::new(String::from("limit: "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532() -> Arc<String> { __nm_konst(2519681021477732151u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532", k_strata_kernel_settings_definition_proble_17431caa_u_k7d71c532__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18__nm_init() -> Arc<String> {
return Arc::new(String::from("setting "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18() -> Arc<String> { __nm_konst(3770550472135745357u64, "k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18", k_strata_kernel_settings_definition_proble_17431caa_u_k8f90ad18__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b__nm_init() -> Arc<String> {
return Arc::new(String::from(": held under the key "));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b() -> Arc<String> { __nm_konst(11328174737330508457u64, "k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b", k_strata_kernel_settings_definition_proble_17431caa_u_ka5c8957b__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8__nm_init() -> Arc<String> {
return Arc::new(String::from(": the name is that of a platform setting (SET-003)"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8() -> Arc<String> { __nm_konst(14292240588458368711u64, "k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8", k_strata_kernel_settings_definition_proble_17431caa_u_ka8bfe8e8__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb__nm_init() -> Arc<String> {
return Arc::new(String::from(": a lock is by the platform or the tenant"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb() -> Arc<String> { __nm_konst(17808372216506965902u64, "k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb", k_strata_kernel_settings_definition_proble_17431caa_u_kad948ebb__nm_init) }

fn k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549__nm_init() -> Arc<String> {
return Arc::new(String::from(": a setting allows at least one level"));
}

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549() -> Arc<String> { __nm_konst(11835755745541383360u64, "k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549", k_strata_kernel_settings_definition_proble_17431caa_u_kb5e09549__nm_init) }

pub fn k_strata_kernel_settings_definition_proble_17431caa_u_l_56(mut cp_57: Tstrata_types_SettingDef, mut a0: Arc<String>) -> u8 {
let mut t_58: Arc<String> = Arc::new(String::new());
t_58 = cp_57.f_0.f_0;
return __nm_seq(&*{a0}, &*{t_58});
}

pub fn k_strata_kernel_settings_definition_proble_3256fd2f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_settings_PLATFORM_SETTINGS_4a77ca1f(0u8);
return k_strata_kernel_settings_definition_proble_17431caa_u(a0, t_0, a1);
}

pub fn k_strata_kernel_settings_is_open_4b796051_u(mut a0: Tstrata_types_SettingDef, mut a1: Tstrata_types_SettingLevel) -> u8 {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_1: u8 = 0u8;
let mut v_2: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_1 = k_std_set_has_bc5e3875_u(t_0, a0.f_4, a1.clone());
if (t_1) != 0 {
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0a901e80::C0 => {
r_5 = 1u8;
}
__nm_Tstd_Option_0a901e80::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_settings_rank_94d462f4(a1);
t_4 = k_strata_kernel_settings_rank_94d462f4(v_2);
r_5 = (((t_3) <= (t_4)) as u8);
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

pub fn k_strata_kernel_settings_platform_definiti_0b489131(mut a0: u8) -> Arc<Vec<Tstrata_types_SettingDef>> {
let mut t_0: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_SettingType = Tstrata_types_SettingType::__nm_zero();
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_6: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_7: Tstd_Option_0a901e80 = Tstd_Option_0a901e80::__nm_zero();
let mut t_8: Tstd_Option_3c059af0 = Tstd_Option_3c059af0::__nm_zero();
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_10: Tstd_Option_94b86190 = Tstd_Option_94b86190::__nm_zero();
let mut t_11: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
t_0 = k_strata_kernel_settings_platform_definiti_0b489131_kead43e20();
t_1 = k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede();
t_2 = k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263();
t_3 = k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da();
t_4 = k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d();
t_5 = k_strata_kernel_settings_platform_definiti_0b489131_k60954f21();
t_6 = k_std_set_singleton_787f1cf2(t_5);
t_7 = k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23();
t_8 = k_strata_kernel_settings_platform_definiti_0b489131_k976c9351();
t_9 = k_strata_kernel_settings_platform_definiti_0b489131_k1404855c();
t_10 = k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3();
t_11 = Tstrata_types_SettingDef { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10 };
return { let mut __t = t_0; let __v = t_11; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
}

fn k_strata_kernel_settings_platform_definiti_0b489131_k1404855c__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("Who may see the display names of the members a view names: members (signed-in readers, the default), everyone (anonymous readers too) or nobody. A reader always sees their own name.")))) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k1404855c() -> Tstd_Option_ac72a09a { __nm_konst(17682782958468998271u64, "k_strata_kernel_settings_platform_definiti_0b489131_k1404855c", k_strata_kernel_settings_platform_definiti_0b489131_k1404855c__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23__nm_init() -> Tstd_Option_0a901e80 {
return Tstd_Option_0a901e80 { v: Arc::new(__nm_Tstd_Option_0a901e80::C0) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23() -> Tstd_Option_0a901e80 { __nm_konst(18010674818694017256u64, "k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23", k_strata_kernel_settings_platform_definiti_0b489131_k237a3d23__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263__nm_init() -> Arc<String> {
return Arc::new(String::from("Who sees member names"));
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263() -> Arc<String> { __nm_konst(2303135257036636603u64, "k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263", k_strata_kernel_settings_platform_definiti_0b489131_k25f6e263__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3__nm_init() -> Tstd_Option_94b86190 {
let mut t_0: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_SettingAllowed = Tstrata_types_SettingAllowed::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("members")))) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("everyone")))) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("nobody")))) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.settings.platform_definitions", &mut __t, __v); __t };
t_7 = Tstrata_types_SettingAllowed { v: Arc::new(__nm_Tstrata_types_SettingAllowed::C0(t_6)) };
return Tstd_Option_94b86190 { v: Arc::new(__nm_Tstd_Option_94b86190::C1(t_7)) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3() -> Tstd_Option_94b86190 { __nm_konst(17101026195846528939u64, "k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3", k_strata_kernel_settings_platform_definiti_0b489131_k53f07ce3__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k60954f21__nm_init() -> Tstrata_types_SettingLevel {
return Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k60954f21() -> Tstrata_types_SettingLevel { __nm_konst(9695801474320242952u64, "k_strata_kernel_settings_platform_definiti_0b489131_k60954f21", k_strata_kernel_settings_platform_definiti_0b489131_k60954f21__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da__nm_init() -> Tstrata_types_SettingType {
return Tstrata_types_SettingType { f_0: Arc::new(String::from("string")) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da() -> Tstrata_types_SettingType { __nm_konst(12172482173137392403u64, "k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da", k_strata_kernel_settings_platform_definiti_0b489131_k83e5d9da__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k976c9351__nm_init() -> Tstd_Option_3c059af0 {
return Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k976c9351() -> Tstd_Option_3c059af0 { __nm_konst(8784997234235849131u64, "k_strata_kernel_settings_platform_definiti_0b489131_k976c9351", k_strata_kernel_settings_platform_definiti_0b489131_k976c9351__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede__nm_init() -> Tstrata_types_SettingId {
return Tstrata_types_SettingId { f_0: Arc::new(String::from("member_names")) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede() -> Tstrata_types_SettingId { __nm_konst(3853123806959685156u64, "k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede", k_strata_kernel_settings_platform_definiti_0b489131_k9c2dfede__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(Arc::new(String::from("members")))) };
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d() -> Tstrata_types_Value { __nm_konst(11003138168597399741u64, "k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d", k_strata_kernel_settings_platform_definiti_0b489131_kba8e490d__nm_init) }

fn k_strata_kernel_settings_platform_definiti_0b489131_kead43e20__nm_init() -> Arc<Vec<Tstrata_types_SettingDef>> {
return Arc::new(Vec::<Tstrata_types_SettingDef>::new());
}

pub fn k_strata_kernel_settings_platform_definiti_0b489131_kead43e20() -> Arc<Vec<Tstrata_types_SettingDef>> { __nm_konst(12791437059552088268u64, "k_strata_kernel_settings_platform_definiti_0b489131_kead43e20", k_strata_kernel_settings_platform_definiti_0b489131_kead43e20__nm_init) }

pub fn k_strata_kernel_settings_rank_94d462f4(mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut r_0: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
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

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u(mut a0: Arc<String>, mut a1: Tstrata_types_Value) -> Tstd_Option_01f6520e {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut v_2: u8 = 0u8;
let mut v_3: i64 = 0i64;
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: i64 = 0i64;
let mut v_6: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_7: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_8: u8 = 0u8;
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_13: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_22: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: u8 = 0u8;
let mut v_25: u8 = 0u8;
let mut v_26: i64 = 0i64;
let mut v_27: Arc<String> = Arc::new(String::new());
let mut v_28: i64 = 0i64;
let mut v_29: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_30: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_35: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_36: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_37: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_45: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: u8 = 0u8;
let mut v_48: u8 = 0u8;
let mut v_49: i64 = 0i64;
let mut v_50: Arc<String> = Arc::new(String::new());
let mut v_51: i64 = 0i64;
let mut v_52: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_53: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_54: u8 = 0u8;
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_58: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_59: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_60: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_68: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_69: Arc<String> = Arc::new(String::new());
let mut t_70: u8 = 0u8;
let mut v_71: u8 = 0u8;
let mut v_72: i64 = 0i64;
let mut v_73: Arc<String> = Arc::new(String::new());
let mut v_74: i64 = 0i64;
let mut v_75: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_76: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_77: u8 = 0u8;
let mut t_78: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_79: Arc<String> = Arc::new(String::new());
let mut t_80: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_81: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_82: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_83: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_91: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut t_92: Tstd_Option_19fb4d02 = Tstd_Option_19fb4d02::__nm_zero();
let mut t_93: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut v_96: Tstrata_kernel_declared_types_DeclaredType = Tstrata_kernel_declared_types_DeclaredType::__nm_zero();
let mut t_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_98: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_99: Arc<String> = Arc::new(String::new());
let mut t_100: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_101: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_102: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut v_103: Arc<String> = Arc::new(String::new());
let mut t_104: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_105: Tstd_Tuple2_72ac6b2c = Tstd_Tuple2_72ac6b2c::__nm_zero();
let mut r_106: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_107: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_108: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_109: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_110: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
let mut r_111: Tstd_Option_01f6520e = Tstd_Option_01f6520e::__nm_zero();
t_0 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_2 = __f0.clone();
r_8 = 1u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_3 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_4 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_5 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_6 = __f0.clone();
r_8 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_7 = __f0.clone();
r_8 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_8) != 0 {
t_9 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_12 = Tstd_Tuple2_72ac6b2c { f_0: t_11, f_1: v_10 };
r_13 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_12)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_13;
} else {
t_14 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_15 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_16 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_17 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_18 = __nm_cat(t_17, &*{a0});
t_19 = __nm_cat(t_16, &*{t_18});
t_20 = __nm_cat(t_15, &*{t_19});
t_21 = Tstd_Tuple2_72ac6b2c { f_0: t_14, f_1: t_20 };
r_22 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_21)) };
}
r_111 = r_22;
} else {
t_23 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4();
t_24 = __nm_seq(&*{a0.clone()}, &*{t_23});
if (t_24) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_25 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_26 = __f0.clone();
r_31 = 1u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_27 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_28 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_29 = __f0.clone();
r_31 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_30 = __f0.clone();
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_31) != 0 {
t_32 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_35 = Tstd_Tuple2_72ac6b2c { f_0: t_34, f_1: v_33 };
r_36 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_35)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_36;
} else {
t_37 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_38 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_39 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_40 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_41 = __nm_cat(t_40, &*{a0});
t_42 = __nm_cat(t_39, &*{t_41});
t_43 = __nm_cat(t_38, &*{t_42});
t_44 = Tstd_Tuple2_72ac6b2c { f_0: t_37, f_1: t_43 };
r_45 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_44)) };
}
r_110 = r_45;
} else {
t_46 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383();
t_47 = __nm_seq(&*{a0.clone()}, &*{t_46});
if (t_47) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_48 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_49 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_50 = __f0.clone();
r_54 = 1u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_51 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_52 = __f0.clone();
r_54 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_53 = __f0.clone();
r_54 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_54) != 0 {
t_55 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_59 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_56 = __f0;
t_57 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_58 = Tstd_Tuple2_72ac6b2c { f_0: t_57, f_1: v_56 };
r_59 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_58)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_59;
} else {
t_60 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_61 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_62 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_63 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_64 = __nm_cat(t_63, &*{a0});
t_65 = __nm_cat(t_62, &*{t_64});
t_66 = __nm_cat(t_61, &*{t_65});
t_67 = Tstd_Tuple2_72ac6b2c { f_0: t_60, f_1: t_66 };
r_68 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_67)) };
}
r_109 = r_68;
} else {
t_69 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c();
t_70 = __nm_seq(&*{a0.clone()}, &*{t_69});
if (t_70) != 0 {
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_71 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_72 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_73 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_74 = __f0.clone();
r_77 = 1u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_75 = __f0.clone();
r_77 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_76 = __f0.clone();
r_77 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_77) != 0 {
t_78 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_82 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_79 = __f0;
t_80 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_81 = Tstd_Tuple2_72ac6b2c { f_0: t_80, f_1: v_79 };
r_82 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_81)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_82;
} else {
t_83 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_84 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9();
t_85 = k_strata_kernel_types_Value_kind_9a8444fc(a1);
t_86 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff();
t_87 = __nm_cat(t_86, &*{a0});
t_88 = __nm_cat(t_85, &*{t_87});
t_89 = __nm_cat(t_84, &*{t_88});
t_90 = Tstd_Tuple2_72ac6b2c { f_0: t_83, f_1: t_89 };
r_91 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_90)) };
}
r_108 = r_91;
} else {
t_92 = k_strata_kernel_declared_types_lookup_5619b262(a0.clone());
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19fb4d02::C0 => {
t_93 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_94 = k_strata_kernel_settings_unknown_type_34f4eaeb(a0);
t_95 = Tstd_Tuple2_72ac6b2c { f_0: t_93, f_1: t_94 };
r_107 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_95)) };
}
__nm_Tstd_Option_19fb4d02::C1(__f0) => {
v_96 = __f0;
t_97 = k_strata_kernel_declared_types_value_probl_ddbc156d_u(v_96, a1.clone());
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_98 = k_strata_kernel_limits_value_problem_5fb13762(a1);
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_102 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_99 = __f0;
t_100 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d();
t_101 = Tstd_Tuple2_72ac6b2c { f_0: t_100, f_1: v_99 };
r_102 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_101)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_102;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_103 = __f0;
t_104 = k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432();
t_105 = Tstd_Tuple2_72ac6b2c { f_0: t_104, f_1: v_103 };
r_106 = Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C1(t_105)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_106;
}
_ => {
__nm_trap();
}
}
}
r_108 = r_107;
}
r_109 = r_108;
}
r_110 = r_109;
}
r_111 = r_110;
}
return r_111;
}

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383__nm_init() -> Arc<String> {
return Arc::new(String::from("string"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383() -> Arc<String> { __nm_konst(17879189283242352381u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k0d116383__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b() -> Arc<String> { __nm_konst(1892131475710108671u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k1fde4a0b__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a value of type "));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff() -> Arc<String> { __nm_konst(10219615477496368650u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k321715ff__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4__nm_init() -> Arc<String> {
return Arc::new(String::from("i64"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4() -> Arc<String> { __nm_konst(2111805060209646632u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k5cfd33a4__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C9) };
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432() -> Tstrata_types_ErrorKind { __nm_konst(15668001000350112952u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k67d5b432__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9__nm_init() -> Arc<String> {
return Arc::new(String::from("a "));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9() -> Arc<String> { __nm_konst(9191766233748561461u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9", k_strata_kernel_settings_type_problem_e4ffa5bd_u_k7ab0cde9__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d() -> Tstrata_types_ErrorKind { __nm_konst(2937605135372268360u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d", k_strata_kernel_settings_type_problem_e4ffa5bd_u_kca34010d__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590__nm_init() -> Tstd_Option_01f6520e {
return Tstd_Option_01f6520e { v: Arc::new(__nm_Tstd_Option_01f6520e::C0) };
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590() -> Tstd_Option_01f6520e { __nm_konst(5686928530742359705u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590", k_strata_kernel_settings_type_problem_e4ffa5bd_u_kcd77c590__nm_init) }

fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c__nm_init() -> Arc<String> {
return Arc::new(String::from("timestamp"));
}

pub fn k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c() -> Arc<String> { __nm_konst(16958707652976867934u64, "k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c", k_strata_kernel_settings_type_problem_e4ffa5bd_u_ke92fb87c__nm_init) }

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_9 = k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e();
} else {
t_2 = k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035();
t_3 = k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06();
t_4 = k_strata_kernel_declared_types_names_c08aecaf(0u8);
t_5 = k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69();
t_6 = __nm_cat(t_4, &*{t_5});
t_7 = __nm_cat(t_3, &*{t_6});
t_8 = __nm_cat(a0, &*{t_7});
r_9 = __nm_cat(t_2, &*{t_8});
}
return r_9;
}

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69__nm_init() -> Arc<String> {
return Arc::new(String::from(")"));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69() -> Arc<String> { __nm_konst(16481556945514971462u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69", k_strata_kernel_settings_unknown_type_34f4eaeb_k0bd33e69__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627__nm_init() -> Arc<String> {
return Arc::new(String::from("f64"));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627() -> Arc<String> { __nm_konst(14656252707253105503u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627", k_strata_kernel_settings_unknown_type_34f4eaeb_k0c31b627__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e__nm_init() -> Arc<String> {
return Arc::new(String::from("type f64 has no value in the kernel's value algebra, which holds no float"));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e() -> Arc<String> { __nm_konst(4028235093341273679u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e", k_strata_kernel_settings_unknown_type_34f4eaeb_k34d33c1e__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035__nm_init() -> Arc<String> {
return Arc::new(String::from("type "));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035() -> Arc<String> { __nm_konst(16816417689536067577u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035", k_strata_kernel_settings_unknown_type_34f4eaeb_k4701d035__nm_init) }

fn k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not one the kernel holds: bool, i64, string, timestamp, or a declared type ("));
}

pub fn k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06() -> Arc<String> { __nm_konst(2691686832747903662u64, "k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06", k_strata_kernel_settings_unknown_type_34f4eaeb_k6b8cec06__nm_init) }

pub fn k_strata_kernel_settings_view_argument_pro_ad5724a0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SettingId) -> Tstd_Option_ac72a09a {
return k_strata_kernel_definitions_setting_refere_52ff3485_u(a0, a1);
}

