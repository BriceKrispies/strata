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
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_definitions::*;
use nmk_strata_kernel_dependencies::*;
use nmk_strata_kernel_duties::*;
use nmk_strata_kernel_erasure::*;
use nmk_strata_kernel_holds::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_ledger_cyc::*;
use nmk_strata_kernel_ledger_policy::*;
use nmk_strata_kernel_ledger_transaction::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_object_meta::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_retention::*;
use nmk_strata_kernel_rewrite::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_settings::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub struct Tstrata_kernel_computed_Dependent {
pub f_0: Tstrata_types_ObjectTypeId,
pub f_1: Tstrata_types_FieldId,
pub f_2: Tstd_Set_284063f7,
}

impl Tstrata_kernel_computed_Dependent {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_computed_Dependent { f_0: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_2: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
}

pub fn k_strata_kernel_computed_dependents_75365040_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId) -> Arc<Vec<Tstrata_kernel_computed_Dependent>> {
let mut t_0: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeDef>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_16: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_17: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_18: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_20: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_21: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_22: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_26: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_27: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_30: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_31: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_32: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_42: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut r_43: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut r_44: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut r_45: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut r_46: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_values_0e7cc881(t_0);
t_2 = Arc::new(Vec::<Tstrata_kernel_computed_Dependent>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.computed.dependents");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_2.clone();
t_9 = k_std_map_values_e3472a93(t_8);
t_10 = t_3;
t_12 = 0u64;
t_13 = (t_9.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.computed.dependents");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_9[__nm_ix(t_12)].clone();
t_15 = t_11.f_2.clone();
t_16 = k_strata_kernel_types_FieldType_ref_target_01044950(t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_46 = t_10;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_17 = __f0.clone();
t_18 = t_4.f_2.clone();
t_19 = k_std_map_values_e3472a93(t_18);
t_20 = k_std_set_empty_f00da84b();
t_21 = t_20;
t_23 = 0u64;
t_24 = (t_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.computed.dependents");
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_19[__nm_ix(t_23)].clone();
t_26 = t_22.f_9.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_31 = t_21;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_27 = __f0.clone();
t_28 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_29 = t_11.f_0.clone();
t_30 = k_strata_kernel_computed_through_names_7ccd5451_u(v_27, t_29);
r_31 = k_std_set_union_d531662b_u(t_28, t_21, t_30);
}
_ => {
__nm_trap();
}
}
}
t_21 = r_31;
t_23 = (t_23).wrapping_add(1u64);
}
x_32 = t_21;
t_33 = v_17.f_2.clone();
t_34 = ((t_33) ^ (1u8));
if (t_34) != 0 {
t_35 = v_17.f_0.clone();
t_36 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_35, a1.clone());
if (t_36) != 0 {
t_37 = Big::S(0i64);
t_38 = k_std_set_size_09cafd70(x_32.clone());
t_39 = __nm_blt(t_37, t_38);
if (t_39) != 0 {
t_40 = t_4.f_0.clone();
t_41 = t_11.f_0.clone();
t_42 = Tstrata_kernel_computed_Dependent { f_0: t_40, f_1: t_41, f_2: x_32 };
r_43 = { let mut __t = t_10; let __v = t_42; __nm_push("strata.kernel.computed.dependents", &mut __t, __v); __t };
} else {
r_43 = t_10;
}
r_44 = r_43;
} else {
r_44 = t_10;
}
r_45 = r_44;
} else {
r_45 = t_10;
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_46;
t_12 = (t_12).wrapping_add(1u64);
}
t_3 = t_10;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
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

pub fn k_strata_kernel_computed_through_names_7ccd5451_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_types_FieldId) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut r_19: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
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
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_47: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_52: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_54: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_57: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_computed_nodes_bcc8bc0d(a0);
t_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.computed.through_names");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_8 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
t_14 = Tstrata_types_Scope { v: Arc::new(__nm_Tstrata_types_Scope::C0) };
t_15 = k_strata_types_Scope_eq_5d023ac2_u(v_11, t_14);
t_16 = a1.f_0.clone();
t_17 = __nm_seq(&*(v_12), &*(t_16));
t_18 = ((t_15) & (t_17));
if (t_18) != 0 {
r_19 = { let mut __t = t_3; let __v = v_13; __nm_push("strata.kernel.computed.through_names", &mut __t, __v); __t };
} else {
r_19 = t_3;
}
r_57 = r_19;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_20 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C4 => {
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C5 => {
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_21 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_22 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_23 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_24 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_30 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_31 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_32 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_37 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_38 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_39 = __f0.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_40 = __f0.clone();
v_41 = __f1.clone();
v_42 = __f2.clone();
v_43 = __f3.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_57 = t_3;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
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
return k_std_set_of_array_7ceb5b19_u(t_0, t_3);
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

pub fn k_strata_kernel_operations_known_fb0f68d4_u(mut a0: Tstrata_types_Expr, mut a1: Tstd_Option_f8e46209, mut a2: Tstd_Map_7ba94ddd) -> Tstd_Option_c822ccc5 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_5: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_7: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut r_9: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_10: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_15: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_16: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_17: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_18: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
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
let mut v_40: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_41: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_42: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_46: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_48: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_49: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_50: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_51: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_0)) };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_9 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_3 = __f0.clone();
t_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_3)) };
t_5 = k_strata_kernel_expr_attribute_c35d369f_u(t_4, v_2);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_6 = __f0.clone();
r_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C1(v_6)) };
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_7 = __f0.clone();
r_8 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
_ => {
__nm_trap();
}
}
}
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
r_51 = r_9;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_13 = __f0.clone();
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_51 = k_std_map_get_ede6dc89_u(t_14, a2, v_13);
}
__nm_Tstrata_types_Expr::C4 => {
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C5 => {
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_15 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_16 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_17 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_18 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_24 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_25 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_26 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_31 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_32 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_33 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
v_37 = __f3.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_50 = __f0.clone();
r_51 = Tstd_Option_c822ccc5 { v: Arc::new(__nm_Tstd_Option_c822ccc5::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

pub fn k_strata_kernel_operations_known_fields_d0e7bca0_u(mut a0: Tstd_Map_43abfc77, mut a1: Tstd_Option_f8e46209, mut a2: Tstd_Map_7ba94ddd) -> Tstd_Map_53439446 {
let mut t_0: Arc<Vec<Tstd_Tuple2_a2ca5eaf>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_2: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_3: Tstd_Tuple2_a2ca5eaf = Tstd_Tuple2_a2ca5eaf::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_12: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
t_0 = k_std_map_entries_72a575c4(a0);
t_1 = k_std_map_empty_4af37d18();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.operations.known_fields");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_1.clone();
t_8 = k_strata_kernel_operations_known_fb0f68d4_u(t_7, a1.clone(), a2.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_12 = t_2;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = t_3.f_0.clone();
r_12 = k_std_map_insert_a112722b_u(t_10, t_2, t_11, v_9);
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_operations_needs_ab004dea_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantOperationId, mut a2: Tstd_Map_7ba94ddd, mut a3: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
t_0 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) };
return k_strata_kernel_operations_plan_e45a5da5_u(a0, t_0, a1, a2, a3);
}

pub fn k_strata_kernel_operations_operation_of_668aa93b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_TenantOperationId) -> Tstd_Option_113152d7 {
let mut t_0: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_1: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_3: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
t_0 = a0.f_12.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_3 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_086d788b_u(t_2, v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_operations_plan_e45a5da5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Option_6085bea9, mut a2: Tstrata_types_TenantOperationId, mut a3: Tstd_Map_7ba94ddd, mut a4: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_0: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_1: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut x_2: Tstd_Option_36a743c9 = Tstd_Option_36a743c9::__nm_zero();
let mut x_3: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_5: Tstrata_types_TenantOperationSubject = Tstrata_types_TenantOperationSubject::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: i64 = 0i64;
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: i64 = 0i64;
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_17: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_19: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_22: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_23: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_24: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_26: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_27: Tstd_Tuple2_98faaeaa = Tstd_Tuple2_98faaeaa::__nm_zero();
let mut r_28: Tstd_Tuple2_98faaeaa = Tstd_Tuple2_98faaeaa::__nm_zero();
let mut x_29: Tstd_Tuple2_98faaeaa = Tstd_Tuple2_98faaeaa::__nm_zero();
let mut x_30: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_31: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_33: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_34: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut t_41: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_42: Arc<str> = Arc::<str>::from("");
let mut v_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_45: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut x_46: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_47: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_48: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_49: u8 = 0u8;
let mut v_50: i64 = 0i64;
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut v_52: i64 = 0i64;
let mut v_53: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_54: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_55: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_56: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_57: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_58: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut x_59: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_60: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_61: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_62: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_63: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_64: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut t_68: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_69: u8 = 0u8;
let mut t_70: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_71: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_72: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_73: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_74: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut r_75: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_76: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_77: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_78: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_79: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_80: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_84: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_85: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_86: u8 = 0u8;
let mut v_87: i64 = 0i64;
let mut v_88: Arc<str> = Arc::<str>::from("");
let mut v_89: i64 = 0i64;
let mut v_90: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_91: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_92: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_93: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_94: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_95: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_96: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_97: u64 = 0u64;
let mut t_98: u64 = 0u64;
let mut t_100: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_101: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_103: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_105: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_106: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_107: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_108: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_109: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_110: Arc<str> = Arc::<str>::from("");
let mut v_111: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_112: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_113: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_115: Arc<str> = Arc::<str>::from("");
let mut v_116: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut v_118: Arc<str> = Arc::<str>::from("");
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_122: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut t_123: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut t_124: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_125: u64 = 0u64;
let mut t_126: u64 = 0u64;
let mut v_128: Arc<str> = Arc::<str>::from("");
let mut v_129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_130: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut v_132: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_133: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_134: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_135: Arc<str> = Arc::<str>::from("");
let mut v_136: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_137: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_140: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_141: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_143: Arc<str> = Arc::<str>::from("");
let mut v_144: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_145: u8 = 0u8;
let mut t_146: Tstd_Tuple3_16466d56 = Tstd_Tuple3_16466d56::__nm_zero();
let mut r_147: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut v_148: Arc<str> = Arc::<str>::from("");
let mut v_149: Arc<str> = Arc::<str>::from("");
let mut v_150: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_151: Arc<str> = Arc::<str>::from("");
let mut v_152: Arc<str> = Arc::<str>::from("");
let mut v_153: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_154: Arc<str> = Arc::<str>::from("");
let mut v_155: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_156: Arc<str> = Arc::<str>::from("");
let mut v_157: Arc<str> = Arc::<str>::from("");
let mut v_158: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut v_160: Arc<str> = Arc::<str>::from("");
let mut v_161: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_163: Arc<str> = Arc::<str>::from("");
let mut v_164: Arc<str> = Arc::<str>::from("");
let mut v_165: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_166: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_167: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_168: Arc<str> = Arc::<str>::from("");
let mut v_169: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_170: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_171: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_172: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut v_173: Tstd_Tuple3_16466d56 = Tstd_Tuple3_16466d56::__nm_zero();
let mut r_174: Tstd_Option_44cd6790 = Tstd_Option_44cd6790::__nm_zero();
let mut v_175: Tstd_Tuple3_16466d56 = Tstd_Tuple3_16466d56::__nm_zero();
let mut t_176: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_177: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_178: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut r_179: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_180: Arc<str> = Arc::<str>::from("");
let mut v_181: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_182: Arc<str> = Arc::<str>::from("");
let mut v_183: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_184: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_185: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_186: u64 = 0u64;
let mut t_187: u64 = 0u64;
let mut t_189: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_190: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_191: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_192: Arc<str> = Arc::<str>::from("");
let mut v_193: Arc<str> = Arc::<str>::from("");
let mut v_194: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut t_197: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_198: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut t_199: Tstrata_types_TenantOperationStep = Tstrata_types_TenantOperationStep::__nm_zero();
let mut t_200: u64 = 0u64;
let mut t_201: u64 = 0u64;
let mut v_203: Arc<str> = Arc::<str>::from("");
let mut v_204: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_205: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_206: Arc<str> = Arc::<str>::from("");
let mut v_207: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_208: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_209: Tstd_Map_43abfc77 = Tstd_Map_43abfc77::__nm_zero();
let mut v_210: Arc<str> = Arc::<str>::from("");
let mut v_211: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_212: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_213: Arc<str> = Arc::<str>::from("");
let mut v_214: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut v_215: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_216: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_217: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_218: Arc<str> = Arc::<str>::from("");
let mut v_219: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_220: Arc<str> = Arc::<str>::from("");
let mut v_221: Arc<str> = Arc::<str>::from("");
let mut v_222: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_223: Arc<str> = Arc::<str>::from("");
let mut v_224: Arc<str> = Arc::<str>::from("");
let mut v_225: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut v_226: Arc<str> = Arc::<str>::from("");
let mut v_227: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_228: u8 = 0u8;
let mut r_229: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_230: Arc<str> = Arc::<str>::from("");
let mut v_231: Arc<str> = Arc::<str>::from("");
let mut v_232: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_233: Arc<str> = Arc::<str>::from("");
let mut v_234: Arc<str> = Arc::<str>::from("");
let mut v_235: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_236: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_237: Arc<str> = Arc::<str>::from("");
let mut v_238: Arc<str> = Arc::<str>::from("");
let mut v_239: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_240: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_241: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut v_243: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_244: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_245: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_246: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_247: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut r_248: Tstd_Option_3580dc77 = Tstd_Option_3580dc77::__nm_zero();
let mut v_249: Arc<Vec<Tstrata_types_TenantOperationLeg>> = Arc::new(Vec::new());
let mut t_250: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_251: Tstrata_types_TenantOperationLeg = Tstrata_types_TenantOperationLeg::__nm_zero();
let mut t_252: u64 = 0u64;
let mut t_253: u64 = 0u64;
let mut t_255: Tstrata_types_TenantOperationPostingOwner = Tstrata_types_TenantOperationPostingOwner::__nm_zero();
let mut t_256: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_257: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut r_258: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_259: Arc<str> = Arc::<str>::from("");
let mut v_260: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_261: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_264: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_265: Arc<str> = Arc::<str>::from("");
let mut v_266: Tstrata_types_BranchTest = Tstrata_types_BranchTest::__nm_zero();
let mut v_267: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_268: Arc<Vec<Tstrata_types_TenantOperationStep>> = Arc::new(Vec::new());
let mut v_269: Arc<str> = Arc::<str>::from("");
let mut v_270: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_271: Tstrata_types_OperationSettingLevel = Tstrata_types_OperationSettingLevel::__nm_zero();
let mut v_272: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_273: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_274: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = k_strata_kernel_operations_operation_of_668aa93b_u(a0.clone(), a2);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
r_274 = a4;
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_1 = __f0.clone();
x_2 = v_1.f_4.clone();
x_3 = v_1.f_6.clone();
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstd_Option_36a743c9::C0 => {
t_4 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
r_28 = Tstd_Tuple2_98faaeaa { f_0: a4, f_1: t_4 };
}
__nm_Tstd_Option_36a743c9::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = v_5.f_1.clone();
x_8 = k_std_map_get_ede6dc89_u(t_6, a3.clone(), t_7);
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_17 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_16 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_10 = __f0.clone();
r_16 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_11 = __f0.clone();
r_16 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_12 = __f0.clone();
r_16 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_13 = __f0.clone();
r_16 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_14 = __f0.clone();
r_16 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(v_14)) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_15 = __f0.clone();
r_16 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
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
{ let __nm_s = r_17;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
t_18 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
r_27 = Tstd_Tuple2_98faaeaa { f_0: a4, f_1: t_18 };
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_19 = __f0.clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_21 = v_5.f_0.clone();
t_22 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_21, v_19.clone())) };
t_23 = k_std_set_insert_cc1161f9_u(t_20, a4, t_22);
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_26 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_5.f_0.clone();
r_26 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_24, t_25, v_19);
}
_ => {
__nm_trap();
}
}
}
r_27 = Tstd_Tuple2_98faaeaa { f_0: t_23, f_1: r_26 };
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
x_29 = r_28;
x_30 = x_29.f_0.clone();
x_31 = x_29.f_1.clone();
t_32 = k_strata_kernel_definitions_all_steps_a0492d2e(x_3.clone());
t_33 = x_30;
t_35 = 0u64;
t_36 = (t_32.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = t_32[__nm_ix(t_35)].clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
t_41 = k_strata_kernel_operations_known_fields_d0e7bca0_u(v_40, x_31.clone(), a3.clone());
r_273 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_33, v_39, t_41);
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
v_45 = __f3.clone();
x_46 = k_strata_kernel_operations_known_fields_d0e7bca0_u(v_45, x_31.clone(), a3.clone());
t_47 = k_strata_kernel_operations_known_fb0f68d4_u(v_44, x_31.clone(), a3.clone());
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_80 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_33, v_43, x_46);
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_48 = __f0.clone();
{ let __nm_s = v_48;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_79 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_33, v_43, x_46);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_49 = __f0.clone();
r_79 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_33, v_43, x_46);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_50 = __f0.clone();
r_79 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_33, v_43, x_46);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_51 = __f0.clone();
r_79 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_33, v_43, x_46);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_52 = __f0.clone();
r_79 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_33, v_43, x_46);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_53 = __f0.clone();
t_54 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_55 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_43.clone(), v_53.clone())) };
x_56 = k_std_set_insert_cc1161f9_u(t_54, t_33, t_55);
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_58 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_57 = __f0.clone();
r_58 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_57, v_43.clone(), v_53);
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
{ let __nm_s = x_59;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_76 = x_46;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_60 = __f0.clone();
t_61 = k_std_map_entries_53c3aff2(x_46);
t_62 = v_60.f_6.clone();
t_63 = t_62;
t_65 = 0u64;
t_66 = (t_61.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = t_61[__nm_ix(t_65)].clone();
t_68 = t_64.f_1.clone();
t_69 = k_strata_kernel_types_Value_is_null_1f043704(t_68);
if (t_69) != 0 {
t_70 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_71 = t_64.f_0.clone();
r_75 = k_std_map_remove_2e3a8cee_u(t_70, t_63, t_71);
} else {
t_72 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_73 = t_64.f_0.clone();
t_74 = t_64.f_1.clone();
r_75 = k_std_map_insert_a112722b_u(t_72, t_63, t_73, t_74);
}
t_63 = r_75;
t_65 = (t_65).wrapping_add(1u64);
}
r_76 = t_63;
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
r_79 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), x_56, v_43, x_77);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_78 = __f0.clone();
r_79 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(a0.clone(), t_33, v_43, x_46);
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
r_273 = r_80;
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
v_83 = __f2.clone();
t_84 = k_strata_kernel_operations_known_fb0f68d4_u(v_83, x_31.clone(), a3.clone());
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_109 = t_33;
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_85 = __f0.clone();
{ let __nm_s = v_85;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_108 = t_33;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_86 = __f0.clone();
r_108 = t_33;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_87 = __f0.clone();
r_108 = t_33;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_88 = __f0.clone();
r_108 = t_33;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_89 = __f0.clone();
r_108 = t_33;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_90 = __f0.clone();
t_91 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_92 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_82.clone(), v_90.clone())) };
x_93 = k_std_set_insert_cc1161f9_u(t_91, t_33, t_92);
t_94 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(a0.clone(), v_82);
t_95 = x_93;
t_97 = 0u64;
t_98 = (t_94.len() as u64);
'l_L_99: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_97) >= (t_98)) as u8)) != 0 {
break 'l_L_99;
} else {
}
t_96 = t_94[__nm_ix(t_97)].clone();
t_100 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_101 = t_96.f_0.clone();
t_102 = t_101.f_0.clone();
t_103 = t_96.f_1.clone();
t_104 = t_103.f_0.clone();
t_105 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_90.clone())) };
t_106 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_102, t_104, t_105)) };
t_95 = k_std_set_insert_cc1161f9_u(t_100, t_95, t_106);
t_97 = (t_97).wrapping_add(1u64);
}
r_108 = t_95;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_107 = __f0.clone();
r_108 = t_33;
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
r_273 = r_109;
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
v_112 = __f2.clone();
v_113 = __f3.clone();
v_114 = __f4.clone();
v_115 = __f5.clone();
v_116 = __f6.clone();
r_273 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u(a1.clone(), v_111, v_112, v_113, x_31.clone(), a3.clone(), t_33);
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
v_119 = __f2.clone();
v_120 = __f3.clone();
t_121 = k_strata_kernel_definitions_all_steps_a0492d2e(x_3.clone());
t_122 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
t_123 = t_122;
t_125 = 0u64;
t_126 = (t_121.len() as u64);
'l_L_127: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_125) >= (t_126)) as u8)) != 0 {
break 'l_L_127;
} else {
}
t_124 = t_121[__nm_ix(t_125)].clone();
{ let __nm_s = t_123.clone();
match &*__nm_s.v {
__nm_Tstd_Option_44cd6790::C0 => {
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_128 = __f0.clone();
v_129 = __f1.clone();
v_130 = __f2.clone();
r_172 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_131 = __f0.clone();
v_132 = __f1.clone();
v_133 = __f2.clone();
v_134 = __f3.clone();
r_172 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_135 = __f0.clone();
v_136 = __f1.clone();
v_137 = __f2.clone();
r_172 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_138 = __f0.clone();
v_139 = __f1.clone();
v_140 = __f2.clone();
v_141 = __f3.clone();
v_142 = __f4.clone();
v_143 = __f5.clone();
v_144 = __f6.clone();
t_145 = k_std_eq_str_3d2bf7a2_u(v_138, v_118.clone());
if (t_145) != 0 {
t_146 = Tstd_Tuple3_16466d56 { f_0: v_139, f_1: v_140, f_2: v_141 };
r_147 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C1(t_146)) };
} else {
r_147 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
r_172 = r_147;
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_148 = __f0.clone();
v_149 = __f1.clone();
v_150 = __f2.clone();
v_151 = __f3.clone();
r_172 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
v_155 = __f3.clone();
r_172 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_156 = __f0.clone();
v_157 = __f1.clone();
v_158 = __f2.clone();
v_159 = __f3.clone();
r_172 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_160 = __f0.clone();
v_161 = __f1.clone();
v_162 = __f2.clone();
v_163 = __f3.clone();
r_172 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_164 = __f0.clone();
v_165 = __f1.clone();
v_166 = __f2.clone();
v_167 = __f3.clone();
r_172 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
v_170 = __f2.clone();
v_171 = __f3.clone();
r_172 = Tstd_Option_44cd6790 { v: Arc::new(__nm_Tstd_Option_44cd6790::C0) };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_172;
}
__nm_Tstd_Option_44cd6790::C1(__f0) => {
v_173 = __f0.clone();
r_174 = t_123;
}
_ => {
__nm_trap();
}
}
}
t_123 = r_174;
t_125 = (t_125).wrapping_add(1u64);
}
{ let __nm_s = t_123;
match &*__nm_s.v {
__nm_Tstd_Option_44cd6790::C0 => {
r_179 = t_33;
}
__nm_Tstd_Option_44cd6790::C1(__f0) => {
v_175 = __f0.clone();
t_176 = v_175.f_0.clone();
t_177 = v_175.f_1.clone();
t_178 = v_175.f_2.clone();
r_179 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u(a1.clone(), t_176, t_177, t_178, x_31.clone(), a3.clone(), t_33);
}
_ => {
__nm_trap();
}
}
}
r_273 = r_179;
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_180 = __f0.clone();
v_181 = __f1.clone();
v_182 = __f2.clone();
v_183 = __f3.clone();
t_184 = t_33;
t_186 = 0u64;
t_187 = (v_181.len() as u64);
'l_L_188: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_186) >= (t_187)) as u8)) != 0 {
break 'l_L_188;
} else {
}
t_185 = v_181[__nm_ix(t_186)].clone();
t_189 = t_185.f_0.clone();
t_190 = t_185.f_1.clone();
t_191 = t_185.f_2.clone();
t_184 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u(a1.clone(), t_189, t_190, t_191, x_31.clone(), a3.clone(), t_184);
t_186 = (t_186).wrapping_add(1u64);
}
r_273 = t_184;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_192 = __f0.clone();
v_193 = __f1.clone();
v_194 = __f2.clone();
v_195 = __f3.clone();
t_196 = k_strata_kernel_definitions_all_steps_a0492d2e(x_3.clone());
t_197 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
t_198 = t_197;
t_200 = 0u64;
t_201 = (t_196.len() as u64);
'l_L_202: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_200) >= (t_201)) as u8)) != 0 {
break 'l_L_202;
} else {
}
t_199 = t_196[__nm_ix(t_200)].clone();
{ let __nm_s = t_198.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3580dc77::C0 => {
{ let __nm_s = t_199;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationStep::C0(__f0, __f1, __f2) => {
v_203 = __f0.clone();
v_204 = __f1.clone();
v_205 = __f2.clone();
r_246 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C1(__f0, __f1, __f2, __f3) => {
v_206 = __f0.clone();
v_207 = __f1.clone();
v_208 = __f2.clone();
v_209 = __f3.clone();
r_246 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C2(__f0, __f1, __f2) => {
v_210 = __f0.clone();
v_211 = __f1.clone();
v_212 = __f2.clone();
r_246 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C3(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_213 = __f0.clone();
v_214 = __f1.clone();
v_215 = __f2.clone();
v_216 = __f3.clone();
v_217 = __f4.clone();
v_218 = __f5.clone();
v_219 = __f6.clone();
r_246 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C4(__f0, __f1, __f2, __f3) => {
v_220 = __f0.clone();
v_221 = __f1.clone();
v_222 = __f2.clone();
v_223 = __f3.clone();
r_246 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C5(__f0, __f1, __f2, __f3) => {
v_224 = __f0.clone();
v_225 = __f1.clone();
v_226 = __f2.clone();
v_227 = __f3.clone();
t_228 = k_std_eq_str_3d2bf7a2_u(v_224, v_193.clone());
if (t_228) != 0 {
r_229 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C1(v_225)) };
} else {
r_229 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
r_246 = r_229;
}
__nm_Tstrata_types_TenantOperationStep::C6(__f0, __f1, __f2, __f3) => {
v_230 = __f0.clone();
v_231 = __f1.clone();
v_232 = __f2.clone();
v_233 = __f3.clone();
r_246 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_234 = __f0.clone();
v_235 = __f1.clone();
v_236 = __f2.clone();
v_237 = __f3.clone();
r_246 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_238 = __f0.clone();
v_239 = __f1.clone();
v_240 = __f2.clone();
v_241 = __f3.clone();
r_246 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_242 = __f0.clone();
v_243 = __f1.clone();
v_244 = __f2.clone();
v_245 = __f3.clone();
r_246 = Tstd_Option_3580dc77 { v: Arc::new(__nm_Tstd_Option_3580dc77::C0) };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_246;
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
v_247 = __f0.clone();
r_248 = t_198;
}
_ => {
__nm_trap();
}
}
}
t_198 = r_248;
t_200 = (t_200).wrapping_add(1u64);
}
{ let __nm_s = t_198;
match &*__nm_s.v {
__nm_Tstd_Option_3580dc77::C0 => {
r_258 = t_33;
}
__nm_Tstd_Option_3580dc77::C1(__f0) => {
v_249 = __f0.clone();
t_250 = t_33;
t_252 = 0u64;
t_253 = (v_249.len() as u64);
'l_L_254: loop {
__nm_tick("strata.kernel.operations.plan");
if ((((t_252) >= (t_253)) as u8)) != 0 {
break 'l_L_254;
} else {
}
t_251 = v_249[__nm_ix(t_252)].clone();
t_255 = t_251.f_0.clone();
t_256 = t_251.f_1.clone();
t_257 = t_251.f_2.clone();
t_250 = k_strata_kernel_operations_posting_needs_o_d287b6b3_u(a1.clone(), t_255, t_256, t_257, x_31.clone(), a3.clone(), t_250);
t_252 = (t_252).wrapping_add(1u64);
}
r_258 = t_250;
}
_ => {
__nm_trap();
}
}
}
r_273 = r_258;
}
__nm_Tstrata_types_TenantOperationStep::C7(__f0, __f1, __f2, __f3) => {
v_259 = __f0.clone();
v_260 = __f1.clone();
v_261 = __f2.clone();
v_262 = __f3.clone();
t_263 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_264 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_260)) };
r_273 = k_std_set_insert_cc1161f9_u(t_263, t_33, t_264);
}
__nm_Tstrata_types_TenantOperationStep::C8(__f0, __f1, __f2, __f3) => {
v_265 = __f0.clone();
v_266 = __f1.clone();
v_267 = __f2.clone();
v_268 = __f3.clone();
r_273 = t_33;
}
__nm_Tstrata_types_TenantOperationStep::C9(__f0, __f1, __f2, __f3) => {
v_269 = __f0.clone();
v_270 = __f1.clone();
v_271 = __f2.clone();
v_272 = __f3.clone();
r_273 = t_33;
}
_ => {
__nm_trap();
}
}
}
t_33 = r_273;
t_35 = (t_35).wrapping_add(1u64);
}
r_274 = t_33;
}
_ => {
__nm_trap();
}
}
}
return r_274;
}

pub fn k_strata_kernel_operations_posting_needs_o_d287b6b3_u(mut a0: Tstd_Option_6085bea9, mut a1: Tstrata_types_TenantOperationPostingOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Tstd_Option_28e54c83, mut a4: Tstd_Option_f8e46209, mut a5: Tstd_Map_7ba94ddd, mut a6: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut v_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_1: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_2: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_3: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_4: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_6: u8 = 0u8;
let mut v_7: i64 = 0i64;
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Result_a974e693 = Tstrata_types_Result_a974e693::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_11: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_12: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_13: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_14: i64 = 0i64;
let mut v_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_16: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_17: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut r_18: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut r_19: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut x_20: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_21: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_24: u8 = 0u8;
let mut v_25: i64 = 0i64;
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: i64 = 0i64;
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_29: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_34: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_38: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_39: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_40: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_41: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_42: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_43: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_44: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_45: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_46: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_47: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_48: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_48 = a6;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_TenantOperationPostingOwner::C0 => {
r_19 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C1(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(v_1)) };
r_19 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_2)) };
}
__nm_Tstrata_types_TenantOperationPostingOwner::C2(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_kernel_operations_known_fb0f68d4_u(v_3, a4.clone(), a5.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_18 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_5 = __f0.clone();
{ let __nm_s = v_5;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_17 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_6 = __f0.clone();
r_17 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_7 = __f0.clone();
r_17 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_kernel_model_PrincipalId_new_005520f9(v_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
v_10 = __f0.clone();
t_11 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_10)) };
r_13 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_11)) };
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
v_12 = __f0.clone();
r_13 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}
_ => {
__nm_trap();
}
}
}
r_17 = r_13;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_14 = __f0.clone();
r_17 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_15 = __f0.clone();
r_17 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_16 = __f0.clone();
r_17 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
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
x_20 = r_19;
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_32 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from(""))) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_21 = __f0.clone();
t_22 = k_strata_kernel_operations_known_fb0f68d4_u(v_21, a4, a5);
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_31 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_23 = __f0.clone();
{ let __nm_s = v_23;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from(""))) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_24 = __f0.clone();
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_25 = __f0.clone();
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_26 = __f0.clone();
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_26)) };
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_27 = __f0.clone();
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_28 = __f0.clone();
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_29 = __f0.clone();
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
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
x_33 = r_32;
{ let __nm_s = x_20;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_47 = a6;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_34 = __f0.clone();
{ let __nm_s = x_33;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_46 = a6;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_35 = __f0.clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_38 = v_0.f_0.clone();
t_39 = k_strata_kernel_ledger_account_id_baae09fe_u(t_38, v_34.clone(), a2.clone(), v_35.clone());
t_40 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_39)) };
t_41 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_40)) };
t_42 = k_std_set_insert_cc1161f9_u(t_37, a6, t_41);
t_43 = Tstrata_types_LedgerScope { f_0: v_35 };
t_44 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(v_34, a2, t_43)) };
t_45 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_44)) };
r_46 = k_std_set_insert_cc1161f9_u(t_36, t_42, t_45);
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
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
return r_48;
}

pub fn k_strata_kernel_operations_reads_individua_64ec0137(mut a0: Tstrata_types_TenantOperationDef) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8> = (Arc::new(|_p0: Tstrata_types_TenantOperationCondition| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_TenantOperationCondition>> = Arc::new(Vec::new());
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationCondition| -> u8 { k_strata_kernel_operations_reads_individua_64ec0137_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationCondition) -> u8>) };
t_3 = a0.f_5.clone();
return k_std_array_any_fb13375b_u(t_2, t_3);
}

pub fn k_strata_kernel_operations_reads_individua_64ec0137_l_0(mut a0: Tstrata_types_TenantOperationCondition) -> u8 {
let mut t_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
t_1 = a0.f_1.clone();
return k_strata_kernel_operations_reads_individua_68140283(t_1);
}

pub fn k_strata_kernel_operations_reads_individua_68140283(mut a0: Tstrata_types_Expr) -> u8 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_3: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_4: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_8: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_9: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_14: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_18: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_19: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_20: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_23: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_26: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_27: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_28: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_30: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_31: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_32: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_33: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_34: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_37: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_38: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_39: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_42: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_43: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_46: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_47: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_50: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_54: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_56: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_59: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_61: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_64: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_68: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_69: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_71: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_72: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_73: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_76: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_80: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_82: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_83: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_85: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_86: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_88: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_89: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_90: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_91: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_94: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_95: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_97: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_99: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_100: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_101: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_105: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_110: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut v_111: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_113: Arc<dyn Fn(Tstrata_types_Expr) -> u8> = (Arc::new(|_p0: Tstrata_types_Expr| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>);
let mut t_114: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut r_115: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_3 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_2, t_3);
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_8 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_7, t_8);
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
t_13 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_12(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_14 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_13, t_14);
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_15 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_16(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_18 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_17, t_18);
}
__nm_Tstrata_types_Expr::C4 => {
r_115 = 1u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_115 = 1u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_19 = __f0.clone();
r_115 = 1u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_20 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_21(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_23 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_22, t_23);
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_24 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_25(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_27 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_26, t_27);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_28 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_29(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_31 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_30, t_31);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_35(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_37 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_36, t_37);
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_41 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_40(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_42 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_41, t_42);
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_43 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_44(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_46 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_45, t_46);
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_47 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_48(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_50 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_49, t_50);
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_51 = __f0.clone();
t_53 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_52(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_54 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_53, t_54);
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_58 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_57(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_59 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_58, t_59);
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
t_63 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_62(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_64 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_63, t_64);
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_65 = __f0.clone();
t_67 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_66(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_68 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_67, t_68);
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_69 = __f0.clone();
t_71 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_70(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_72 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_71, t_72);
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_73 = __f0.clone();
t_75 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_74(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_76 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_75, t_76);
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_77 = __f0.clone();
v_78 = __f1.clone();
v_79 = __f2.clone();
v_80 = __f3.clone();
t_82 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_81(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_83 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_82, t_83);
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
v_86 = __f2.clone();
t_88 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_87(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_89 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_88, t_89);
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
t_94 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_93(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_95 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_94, t_95);
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
t_99 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_98(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_100 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_99, t_100);
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_103(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_105 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_104, t_105);
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
t_109 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_108(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_110 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_109, t_110);
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_111 = __f0.clone();
t_113 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_operations_reads_individua_68140283_l_112(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
t_114 = k_strata_kernel_operations_children_211c9cc2(a0);
r_115 = k_std_array_any_69022441_u(t_113, t_114);
}
_ => {
__nm_trap();
}
}
}
return r_115;
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_1(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_103(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_108(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_112(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_12(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_16(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_21(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_25(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_29(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_35(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_40(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_44(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_48(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_52(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_57(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_6(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_62(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_66(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_70(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_74(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_81(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_87(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_93(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_reads_individua_68140283_l_98(mut a0: Tstrata_types_Expr) -> u8 {
return k_strata_kernel_operations_reads_individua_68140283(a0);
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_operations_refine_needs_94e8277f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_l_0(mut cp_8: Tstrata_types_TenantState, mut a0: Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_7ba94ddd| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_operations_refine_needs_94e8277f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_5: Tstrata_types_TenantOperationId, mut a0: Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_6: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_7: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_3 = cp_2.f_5.clone();
t_4 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(cp_2)) };
t_6 = k_std_set_empty_e303dcfe();
t_7 = k_strata_kernel_operations_plan_e45a5da5_u(t_3, t_4, cp_5, a0, t_6);
return k_std_set_elements_51b64cf8(t_7);
}

pub fn k_strata_kernel_operations_refine_needs_94e8277f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TenantOperationId, mut a2: Tstd_Map_7ba94ddd) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_2: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_3: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = a0.f_5.clone();
t_1 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(a0)) };
t_2 = k_std_set_empty_e303dcfe();
t_3 = k_strata_kernel_operations_plan_e45a5da5_u(t_0, t_1, a1, a2, t_2);
return k_std_set_elements_51b64cf8(t_3);
}

pub fn k_strata_kernel_operations_result_of_f030807f(mut a0: Tstrata_types_Output) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502> { k_strata_kernel_operations_result_of_f030807f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502>>) };
}

pub fn k_strata_kernel_operations_result_of_f030807f_l_0(mut cp_40: Tstrata_types_Output, mut a0: Tstrata_types_StateRevision) -> Arc<dyn Fn(u8) -> Tstd_Option_e1203502> {
return { let __c0 = cp_40; let __c1 = a0; (Arc::new(move |_a0: u8| -> Tstd_Option_e1203502 { k_strata_kernel_operations_result_of_f030807f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Option_e1203502>) };
}

pub fn k_strata_kernel_operations_result_of_f030807f_l_1(mut cp_2: Tstrata_types_Output, mut cp_27: Tstrata_types_StateRevision, mut a0: u8) -> Tstd_Option_e1203502 {
let mut v_3: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: u64 = 0u64;
let mut v_7: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_8: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_9: Arc<Vec<Tstrata_types_ErasedRecord>> = Arc::new(Vec::new());
let mut v_10: u8 = 0u8;
let mut v_11: Arc<Vec<Tstrata_types_TeamId>> = Arc::new(Vec::new());
let mut v_12: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_14: u8 = 0u8;
let mut v_15: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_17: u64 = 0u64;
let mut v_18: u8 = 0u8;
let mut v_19: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_21: u64 = 0u64;
let mut v_22: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_24: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_25: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_26: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_TenantOperationResult = Tstrata_types_TenantOperationResult::__nm_zero();
let mut v_29: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_33: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_34: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_35: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_36: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_37: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut v_38: u64 = 0u64;
let mut r_39: Tstd_Option_e1203502 = Tstd_Option_e1203502::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_Output::C0 => {
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C1(__f0) => {
v_3 = __f0.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C2 => {
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C3(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C4(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C5(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
v_12 = __f3.clone();
v_13 = __f4.clone();
v_14 = __f5.clone();
v_15 = __f6.clone();
v_16 = __f7.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C6(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C7(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
v_22 = __f0.clone();
v_23 = __f1.clone();
v_24 = __f2.clone();
v_25 = __f3.clone();
v_26 = __f4.clone();
t_28 = Tstrata_types_TenantOperationResult { f_0: v_22, f_1: a0, f_2: v_23, f_3: v_24, f_4: v_25, f_5: v_26, f_6: cp_27 };
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C1(t_28)) };
}
__nm_Tstrata_types_Output::C9(__f0) => {
v_29 = __f0.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C10(__f0, __f1, __f2) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C11(__f0, __f1, __f2) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
v_35 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C12(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_39 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_39;
}

pub fn k_strata_kernel_operations_result_of_f030807f_u(mut a0: Tstrata_types_Output, mut a1: Tstrata_types_StateRevision, mut a2: u8) -> Tstd_Option_e1203502 {
let mut v_0: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_3: u64 = 0u64;
let mut v_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_ErasedRecord>> = Arc::new(Vec::new());
let mut v_7: u8 = 0u8;
let mut v_8: Arc<Vec<Tstrata_types_TeamId>> = Arc::new(Vec::new());
let mut v_9: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_11: u8 = 0u8;
let mut v_12: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_13: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_14: u64 = 0u64;
let mut v_15: u8 = 0u8;
let mut v_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_18: u64 = 0u64;
let mut v_19: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_21: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_22: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_23: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_TenantOperationResult = Tstrata_types_TenantOperationResult::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_LedgerPostingResult>> = Arc::new(Vec::new());
let mut v_26: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_27: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_29: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_30: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_31: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_32: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_33: Tstrata_types_HoldState = Tstrata_types_HoldState::__nm_zero();
let mut v_34: u64 = 0u64;
let mut r_35: Tstd_Option_e1203502 = Tstd_Option_e1203502::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Output::C0 => {
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C1(__f0) => {
v_0 = __f0.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C2 => {
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C3(__f0, __f1, __f2) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
v_3 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C4(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C5(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
v_9 = __f3.clone();
v_10 = __f4.clone();
v_11 = __f5.clone();
v_12 = __f6.clone();
v_13 = __f7.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C6(__f0, __f1, __f2) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
v_16 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C8(__f0, __f1, __f2, __f3, __f4) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
v_23 = __f4.clone();
t_24 = Tstrata_types_TenantOperationResult { f_0: v_19, f_1: a2, f_2: v_20, f_3: v_21, f_4: v_22, f_5: v_23, f_6: a1 };
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C1(t_24)) };
}
__nm_Tstrata_types_Output::C9(__f0) => {
v_25 = __f0.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C10(__f0, __f1, __f2) => {
v_26 = __f0.clone();
v_27 = __f1.clone();
v_28 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C11(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
__nm_Tstrata_types_Output::C12(__f0, __f1, __f2) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
r_35 = Tstd_Option_e1203502 { v: Arc::new(__nm_Tstd_Option_e1203502::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

pub fn k_strata_kernel_transition_apply_change_fec3a354_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_4: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_5: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_6: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_7: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_8: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_11: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_12: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_13: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut r_15: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_16: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_19: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_23: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_24: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_25: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_26: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_27: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_28: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_29: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_30: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_31: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_32: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_33: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_34: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_35: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_36: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_37: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_38: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_39: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_40: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_41: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_42: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_43: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_44: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_45: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_46: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_47: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_50: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_51: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_55: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_57: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_58: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_59: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_63: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_64: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_65: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_66: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_67: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_68: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_69: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_70: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_71: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut v_77: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut r_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_87: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_90: Arc<str> = Arc::<str>::from("");
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_92: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_93: u8 = 0u8;
let mut t_94: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_96: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_97: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_98: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_99: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_100: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_101: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_102: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_103: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_104: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_105: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_109: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_110: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_111: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_112: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_113: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_114: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_115: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_116: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_117: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_129: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_130: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_131: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_132: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_133: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_134: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_135: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_136: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_143: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_144: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_145: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_146: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_150: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_151: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_152: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_153: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_154: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_155: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_156: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_157: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_158: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_165: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_168: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_169: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_170: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_171: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_172: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_173: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_174: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_175: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut x_176: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_180: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_181: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_182: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_183: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_184: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_185: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_186: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_187: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_188: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_198: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_199: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_200: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_201: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_202: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_203: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_204: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_205: u8 = 0u8;
let mut t_206: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_207: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut x_208: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_212: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_213: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_214: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_215: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_216: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_217: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_218: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_219: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_220: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_221: Arc<str> = Arc::<str>::from("");
let mut t_222: Arc<str> = Arc::<str>::from("");
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Arc<str> = Arc::<str>::from("");
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_233: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_234: Arc<str> = Arc::<str>::from("");
let mut t_235: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_236: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_237: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_238: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_239: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_240: u8 = 0u8;
let mut t_241: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_242: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_243: u8 = 0u8;
let mut t_244: u8 = 0u8;
let mut t_245: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_246: Arc<str> = Arc::<str>::from("");
let mut t_247: Arc<str> = Arc::<str>::from("");
let mut t_248: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_249: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_250: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_251: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_252: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_253: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_257: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_258: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_259: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_260: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_261: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_262: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_263: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_264: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_265: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_266: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_267: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_268: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_269: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_270: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_271: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_272: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_273: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_274: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_275: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_276: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_277: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_278: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_279: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_280: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_281: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_282: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_283: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_284: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_285: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_286: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_287: u8 = 0u8;
let mut t_288: Arc<str> = Arc::<str>::from("");
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_291: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_292: Arc<str> = Arc::<str>::from("");
let mut t_293: Arc<str> = Arc::<str>::from("");
let mut t_294: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_295: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_296: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_297: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_298: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_299: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut x_300: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_301: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_302: Arc<str> = Arc::<str>::from("");
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_305: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_306: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_307: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_308: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_309: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_310: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_311: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_312: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_313: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_314: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_315: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_316: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_317: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_318: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_319: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_320: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_321: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_322: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_323: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_324: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_325: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_326: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_327: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_328: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_329: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_330: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_331: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_332: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_333: u8 = 0u8;
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Arc<str> = Arc::<str>::from("");
let mut t_336: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_337: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_338: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_339: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_340: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_341: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_342: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_343: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_344: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_345: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_346: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_347: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_348: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_349: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_350: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_351: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_352: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_353: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_354: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_355: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_356: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_357: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_358: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_359: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_360: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_361: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_362: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_363: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_364: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_368: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_369: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_370: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_371: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_372: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut x_373: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_374: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_375: Arc<str> = Arc::<str>::from("");
let mut t_376: Arc<str> = Arc::<str>::from("");
let mut t_377: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_378: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_379: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_380: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_381: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_382: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_383: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_384: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_385: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_386: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_387: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_388: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_389: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_390: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_391: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_392: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_393: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_394: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_395: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_396: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_397: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_398: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_399: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_400: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_401: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_402: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_403: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_404: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_405: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_406: u8 = 0u8;
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_410: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_411: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_412: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_413: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_414: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_415: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_416: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_417: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_418: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_419: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_420: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_421: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_422: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_423: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_424: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_425: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_426: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_427: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_428: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_429: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_430: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_431: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_432: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_433: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_434: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_435: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_436: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_437: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_438: Arc<str> = Arc::<str>::from("");
let mut t_439: Arc<str> = Arc::<str>::from("");
let mut t_440: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_441: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_442: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_443: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_444: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_445: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_446: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_447: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_448: Arc<str> = Arc::<str>::from("");
let mut t_449: Arc<str> = Arc::<str>::from("");
let mut t_450: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_451: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_452: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_453: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_454: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_455: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_456: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_457: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_458: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_459: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_460: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_461: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_462: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_463: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_464: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_465: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_466: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_467: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_468: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_469: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_470: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_471: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_472: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_473: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_474: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_475: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_476: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_477: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_478: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_479: u8 = 0u8;
let mut t_480: Arc<str> = Arc::<str>::from("");
let mut t_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_483: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_484: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_485: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_486: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_487: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_488: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_489: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_490: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_491: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_492: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_493: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_494: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_495: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_496: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_497: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_498: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_499: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_500: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_501: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_502: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_503: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_504: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_505: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_506: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_507: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_508: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_509: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_510: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_511: Arc<str> = Arc::<str>::from("");
let mut t_512: Arc<str> = Arc::<str>::from("");
let mut t_513: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_514: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_515: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_516: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_517: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_518: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut x_519: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_520: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_521: Arc<str> = Arc::<str>::from("");
let mut t_522: Arc<str> = Arc::<str>::from("");
let mut t_523: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_524: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_525: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_526: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_527: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_528: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_529: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_530: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_531: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_532: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_533: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_534: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_535: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_536: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_537: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_538: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_539: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_540: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_541: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_542: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_543: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_544: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_545: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_546: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_547: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_548: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_549: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_550: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_551: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_552: u8 = 0u8;
let mut t_553: Arc<str> = Arc::<str>::from("");
let mut t_554: Arc<str> = Arc::<str>::from("");
let mut t_555: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_556: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_557: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_558: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_559: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_560: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_561: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_562: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_563: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_564: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_565: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_566: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_567: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_568: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_569: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_570: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_571: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_572: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_573: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_574: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_575: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_576: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_577: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_578: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_579: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_580: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_581: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_582: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_583: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_584: Arc<str> = Arc::<str>::from("");
let mut t_585: Arc<str> = Arc::<str>::from("");
let mut t_586: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_587: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_588: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_589: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_590: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_591: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_592: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_593: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut v_594: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_595: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut t_596: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_597: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_598: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut x_599: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_600: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_601: Arc<str> = Arc::<str>::from("");
let mut t_602: Arc<str> = Arc::<str>::from("");
let mut t_603: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_604: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_605: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_606: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_607: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_608: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_609: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_610: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_611: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_612: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_613: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_614: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_615: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_616: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_617: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_618: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_619: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_620: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_621: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_622: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_623: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_624: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_625: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_626: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_627: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_628: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_629: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_630: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_631: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_632: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut r_633: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut x_634: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_635: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_636: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_637: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>);
let mut x_638: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut t_639: Big = Big::default();
let mut t_640: Big = Big::default();
let mut t_641: u8 = 0u8;
let mut r_642: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut r_643: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut x_644: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_645: Arc<str> = Arc::<str>::from("");
let mut t_646: Arc<str> = Arc::<str>::from("");
let mut t_647: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_648: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_649: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_650: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_651: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_652: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_653: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_654: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_655: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_656: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_657: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_658: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_659: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_660: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_661: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_662: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_663: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_664: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_665: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_666: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_667: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_668: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_669: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_670: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_671: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_672: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_673: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_674: Arc<str> = Arc::<str>::from("");
let mut t_675: Arc<str> = Arc::<str>::from("");
let mut t_676: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_677: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_678: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_679: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_680: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_681: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_682: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_683: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_684: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_685: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_686: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_687: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_688: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_689: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_690: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_691: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_692: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_693: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_694: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_695: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_696: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_697: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_698: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_699: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_700: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_701: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_702: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_703: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_704: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_705: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_706: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_707: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_708: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut v_709: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_710: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_711: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_712: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut r_713: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut x_714: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_715: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_716: Arc<str> = Arc::<str>::from("");
let mut t_717: Arc<str> = Arc::<str>::from("");
let mut t_718: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_719: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_720: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_721: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_722: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_723: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_724: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_725: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_726: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_727: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_728: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_729: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_730: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_731: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_732: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_733: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_734: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_735: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_736: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_737: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_738: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_739: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_740: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_741: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_742: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_743: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_744: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_745: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_746: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_747: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_748: u8 = 0u8;
let mut t_749: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut v_750: Tstd_Map_a25d6b91 = Tstd_Map_a25d6b91::__nm_zero();
let mut r_751: Arc<Vec<Tstrata_types_TriggerDef>> = Arc::new(Vec::new());
let mut t_752: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_753: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_754: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_755: u64 = 0u64;
let mut t_756: u64 = 0u64;
let mut t_758: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_759: u8 = 0u8;
let mut r_760: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut v_761: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut r_762: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut x_763: Tstd_Option_39bada3f = Tstd_Option_39bada3f::__nm_zero();
let mut t_764: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_765: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_766: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_767: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut x_768: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut t_769: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_770: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_771: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut x_772: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_773: Big = Big::default();
let mut t_774: Big = Big::default();
let mut t_775: u8 = 0u8;
let mut r_776: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut r_777: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut x_778: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_779: Arc<str> = Arc::<str>::from("");
let mut t_780: Arc<str> = Arc::<str>::from("");
let mut t_781: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_782: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_783: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_784: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_785: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_786: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_787: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_788: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_789: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_790: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_791: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_792: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_793: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_794: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_795: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_796: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_797: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_798: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_799: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_800: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_801: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_802: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_803: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_804: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_805: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_806: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_807: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_808: Arc<str> = Arc::<str>::from("");
let mut t_809: Arc<str> = Arc::<str>::from("");
let mut t_810: Arc<str> = Arc::<str>::from("");
let mut t_811: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_812: Arc<str> = Arc::<str>::from("");
let mut t_813: Arc<str> = Arc::<str>::from("");
let mut t_814: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_815: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_816: Arc<str> = Arc::<str>::from("");
let mut t_817: Arc<str> = Arc::<str>::from("");
let mut t_818: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_819: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_820: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_821: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_822: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_823: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_824: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_825: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut v_826: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_827: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_828: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_829: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut r_830: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut x_831: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_832: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_833: Arc<str> = Arc::<str>::from("");
let mut t_834: Arc<str> = Arc::<str>::from("");
let mut t_835: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_836: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_837: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_838: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_839: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_840: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_841: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_842: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_843: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_844: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_845: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_846: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_847: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_848: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_849: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_850: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_851: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_852: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_853: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_854: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_855: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_856: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_857: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_858: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_859: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_860: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_861: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_862: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_863: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_864: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut r_865: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut x_866: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut t_867: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_868: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_869: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut x_870: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_871: Big = Big::default();
let mut t_872: Big = Big::default();
let mut t_873: u8 = 0u8;
let mut r_874: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut r_875: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut x_876: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut t_877: Arc<str> = Arc::<str>::from("");
let mut t_878: Arc<str> = Arc::<str>::from("");
let mut t_879: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_880: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_881: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_882: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_883: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_884: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_885: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_886: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_887: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_888: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_889: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_890: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_891: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_892: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_893: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_894: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_895: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_896: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_897: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_898: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_899: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_900: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_901: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_902: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_903: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_904: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_905: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_906: Arc<str> = Arc::<str>::from("");
let mut t_907: Arc<str> = Arc::<str>::from("");
let mut t_908: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_909: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_910: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_911: Tstd_Map_d57eb5a3 = Tstd_Map_d57eb5a3::__nm_zero();
let mut t_912: Tstd_Option_d6ed177d = Tstd_Option_d6ed177d::__nm_zero();
let mut t_913: Tstd_Option_c530722e = Tstd_Option_c530722e::__nm_zero();
let mut t_914: Tstd_Option_e14a480e = Tstd_Option_e14a480e::__nm_zero();
let mut t_915: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut t_916: Tstd_Map_c971934e = Tstd_Map_c971934e::__nm_zero();
let mut t_917: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_918: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_919: Tstd_Option_ebc7eed1 = Tstd_Option_ebc7eed1::__nm_zero();
let mut t_920: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut t_921: Tstd_Option_d569fa66 = Tstd_Option_d569fa66::__nm_zero();
let mut t_922: Tstd_Option_036c948e = Tstd_Option_036c948e::__nm_zero();
let mut t_923: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_924: Tstd_Option_4aadd276 = Tstd_Option_4aadd276::__nm_zero();
let mut t_925: Tstd_Option_08182db2 = Tstd_Option_08182db2::__nm_zero();
let mut t_926: Tstd_Option_b7b7d024 = Tstd_Option_b7b7d024::__nm_zero();
let mut t_927: Tstd_Option_7acb0ed7 = Tstd_Option_7acb0ed7::__nm_zero();
let mut t_928: Tstd_Option_edc7e578 = Tstd_Option_edc7e578::__nm_zero();
let mut t_929: Tstd_Option_5ecd551b = Tstd_Option_5ecd551b::__nm_zero();
let mut t_930: Tstd_Option_ad3387a8 = Tstd_Option_ad3387a8::__nm_zero();
let mut t_931: Tstd_Option_8d0e0e39 = Tstd_Option_8d0e0e39::__nm_zero();
let mut t_932: Tstd_Option_a89b1db4 = Tstd_Option_a89b1db4::__nm_zero();
let mut t_933: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_934: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_935: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_936: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_937: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_938: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_939: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_940: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_941: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_942: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_943: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut v_944: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_945: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut t_946: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_947: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut r_948: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut x_949: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_950: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_951: Arc<str> = Arc::<str>::from("");
let mut t_952: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_953: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_954: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_955: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_956: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_957: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_958: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_959: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_960: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_961: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_962: Arc<str> = Arc::<str>::from("");
let mut t_963: Arc<str> = Arc::<str>::from("");
let mut t_964: Arc<str> = Arc::<str>::from("");
let mut t_965: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_966: Arc<str> = Arc::<str>::from("");
let mut t_967: Arc<str> = Arc::<str>::from("");
let mut t_968: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_969: Arc<str> = Arc::<str>::from("");
let mut t_970: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_971: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_972: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_973: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_974: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_975: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_976: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_977: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_978: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut r_979: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut x_980: Tstd_Option_6ec737ea = Tstd_Option_6ec737ea::__nm_zero();
let mut t_981: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_982: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_983: Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>);
let mut x_984: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_985: Big = Big::default();
let mut t_986: Big = Big::default();
let mut t_987: u8 = 0u8;
let mut r_988: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut r_989: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut x_990: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_991: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_992: Arc<str> = Arc::<str>::from("");
let mut t_993: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_994: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_995: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_996: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_997: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_998: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_999: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1000: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1001: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_1002: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1003: Arc<str> = Arc::<str>::from("");
let mut t_1004: Arc<str> = Arc::<str>::from("");
let mut t_1005: Arc<str> = Arc::<str>::from("");
let mut t_1006: Arc<str> = Arc::<str>::from("");
let mut t_1007: Arc<str> = Arc::<str>::from("");
let mut t_1008: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1009: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_1010: Arc<str> = Arc::<str>::from("");
let mut t_1011: Arc<str> = Arc::<str>::from("");
let mut t_1012: Arc<str> = Arc::<str>::from("");
let mut t_1013: Arc<str> = Arc::<str>::from("");
let mut t_1014: Arc<str> = Arc::<str>::from("");
let mut t_1015: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1016: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1017: Arc<str> = Arc::<str>::from("");
let mut t_1018: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1019: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1020: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_1021: Tstd_Tuple2_9bbf397c = Tstd_Tuple2_9bbf397c::__nm_zero();
let mut t_1022: Arc<str> = Arc::<str>::from("");
let mut t_1023: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1024: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1025: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_1026: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1027: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1028: Arc<str> = Arc::<str>::from("");
let mut t_1029: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1030: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1031: Arc<str> = Arc::<str>::from("");
let mut t_1032: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1033: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1034: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1035: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_1036: Tstd_Tuple2_9bbf397c = Tstd_Tuple2_9bbf397c::__nm_zero();
let mut t_1037: Arc<str> = Arc::<str>::from("");
let mut t_1038: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1039: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1040: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_1041: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1042: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1043: Arc<str> = Arc::<str>::from("");
let mut t_1044: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1045: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1046: Arc<str> = Arc::<str>::from("");
let mut t_1047: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1048: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1049: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1050: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_1051: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1052: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1053: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1054: Arc<str> = Arc::<str>::from("");
let mut t_1055: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1056: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1057: Arc<str> = Arc::<str>::from("");
let mut t_1058: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1059: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1060: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1061: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_1062: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1063: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1064: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1065: Arc<str> = Arc::<str>::from("");
let mut t_1066: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1067: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1068: Arc<str> = Arc::<str>::from("");
let mut t_1069: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1070: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1071: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1072: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_1073: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1074: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1075: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1076: Arc<str> = Arc::<str>::from("");
let mut t_1077: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1078: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1079: Arc<str> = Arc::<str>::from("");
let mut t_1080: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1081: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1082: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1083: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut t_1084: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1085: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1086: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1087: Arc<str> = Arc::<str>::from("");
let mut t_1088: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1089: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1090: Arc<str> = Arc::<str>::from("");
let mut t_1091: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1092: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1093: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1094: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1095: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_1096: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1097: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1098: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1099: Arc<str> = Arc::<str>::from("");
let mut t_1100: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1101: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1102: Arc<str> = Arc::<str>::from("");
let mut t_1103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1104: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1105: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1107: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1108: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1109: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1110: Arc<str> = Arc::<str>::from("");
let mut t_1111: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1112: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1113: Arc<str> = Arc::<str>::from("");
let mut t_1114: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1115: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1116: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1118: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_1119: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1120: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1121: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1122: Arc<str> = Arc::<str>::from("");
let mut t_1123: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1124: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1125: Arc<str> = Arc::<str>::from("");
let mut t_1126: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1127: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1128: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1129: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1130: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1131: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1132: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1133: Arc<str> = Arc::<str>::from("");
let mut t_1134: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1135: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1136: Arc<str> = Arc::<str>::from("");
let mut t_1137: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1138: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1139: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1140: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1141: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1142: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1143: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1144: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1145: Arc<str> = Arc::<str>::from("");
let mut t_1146: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1147: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1148: Arc<str> = Arc::<str>::from("");
let mut t_1149: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1150: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1151: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1153: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1154: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1155: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1156: Arc<str> = Arc::<str>::from("");
let mut t_1157: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1158: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1159: Arc<str> = Arc::<str>::from("");
let mut t_1160: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1161: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1162: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1163: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1164: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1165: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1166: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1167: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1168: Arc<str> = Arc::<str>::from("");
let mut t_1169: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1170: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1171: Arc<str> = Arc::<str>::from("");
let mut t_1172: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1173: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1174: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1175: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1176: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1177: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1178: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1179: Arc<str> = Arc::<str>::from("");
let mut t_1180: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1181: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1182: Arc<str> = Arc::<str>::from("");
let mut t_1183: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1184: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1185: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1186: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1187: u8 = 0u8;
let mut t_1188: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1189: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1190: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1191: Arc<str> = Arc::<str>::from("");
let mut t_1192: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1193: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1194: Arc<str> = Arc::<str>::from("");
let mut t_1195: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1196: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1197: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1198: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_1199: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1200: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1201: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1202: Arc<str> = Arc::<str>::from("");
let mut t_1203: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1204: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1205: Arc<str> = Arc::<str>::from("");
let mut t_1206: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1207: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1208: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1209: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_1210: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1211: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1212: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1213: Arc<str> = Arc::<str>::from("");
let mut t_1214: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1215: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1216: Arc<str> = Arc::<str>::from("");
let mut t_1217: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1218: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1219: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1220: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_1221: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1222: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1223: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1224: Arc<str> = Arc::<str>::from("");
let mut t_1225: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1226: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1227: Arc<str> = Arc::<str>::from("");
let mut t_1228: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1229: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1230: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1231: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_1232: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1233: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1234: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1235: Arc<str> = Arc::<str>::from("");
let mut t_1236: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1237: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1238: Arc<str> = Arc::<str>::from("");
let mut t_1239: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1240: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1241: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1242: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_1243: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1244: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1245: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1246: Arc<str> = Arc::<str>::from("");
let mut t_1247: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1248: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1249: Arc<str> = Arc::<str>::from("");
let mut t_1250: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1251: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1252: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1253: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_1254: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1255: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1256: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1257: Arc<str> = Arc::<str>::from("");
let mut t_1258: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1259: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1260: Arc<str> = Arc::<str>::from("");
let mut t_1261: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1262: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1263: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1264: Arc<str> = Arc::<str>::from("");
let mut t_1265: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1266: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1267: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1268: Arc<str> = Arc::<str>::from("");
let mut t_1269: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1270: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1271: Arc<str> = Arc::<str>::from("");
let mut t_1272: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1273: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1274: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1275: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_1276: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1277: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1278: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1279: Arc<str> = Arc::<str>::from("");
let mut t_1280: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1281: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1282: Arc<str> = Arc::<str>::from("");
let mut t_1283: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1284: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1285: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1286: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_1287: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1288: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1289: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1290: Arc<str> = Arc::<str>::from("");
let mut t_1291: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1292: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1293: Arc<str> = Arc::<str>::from("");
let mut t_1294: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1295: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1296: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1298: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_1299: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1300: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1301: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1302: Arc<str> = Arc::<str>::from("");
let mut t_1303: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1304: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1305: Arc<str> = Arc::<str>::from("");
let mut t_1306: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1307: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1308: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1309: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1310: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1311: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1312: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1313: Arc<str> = Arc::<str>::from("");
let mut t_1314: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1315: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1316: Arc<str> = Arc::<str>::from("");
let mut t_1317: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1318: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1319: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1320: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1321: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1322: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1323: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1324: Arc<str> = Arc::<str>::from("");
let mut t_1325: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1326: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1327: Arc<str> = Arc::<str>::from("");
let mut t_1328: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1329: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1330: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1331: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1332: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1333: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1334: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1335: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut t_1336: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut v_1337: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1338: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1339: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_1340: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1341: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1342: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1343: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_1344: Arc<str> = Arc::<str>::from("");
let mut t_1345: Arc<str> = Arc::<str>::from("");
let mut t_1346: Arc<str> = Arc::<str>::from("");
let mut t_1347: Arc<str> = Arc::<str>::from("");
let mut t_1348: Arc<str> = Arc::<str>::from("");
let mut t_1349: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1350: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1351: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1352: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1353: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_1354: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1355: Arc<str> = Arc::<str>::from("");
let mut t_1356: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_1357: u8 = 0u8;
let mut t_1358: u8 = 0u8;
let mut t_1359: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1360: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1361: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_1362: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_1363: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_1364: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1365: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut x_1366: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1367: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1368: Arc<str> = Arc::<str>::from("");
let mut t_1369: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_1370: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_1371: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_1372: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1373: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1374: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_1375: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1376: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1377: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1378: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_1379: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1380: Arc<str> = Arc::<str>::from("");
let mut t_1381: Arc<str> = Arc::<str>::from("");
let mut t_1382: Arc<str> = Arc::<str>::from("");
let mut t_1383: Arc<str> = Arc::<str>::from("");
let mut t_1384: Arc<str> = Arc::<str>::from("");
let mut t_1385: Arc<str> = Arc::<str>::from("");
let mut t_1386: Arc<str> = Arc::<str>::from("");
let mut t_1387: Arc<str> = Arc::<str>::from("");
let mut t_1388: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1389: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1390: Arc<str> = Arc::<str>::from("");
let mut t_1391: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1392: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1393: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1394: Arc<str> = Arc::<str>::from("");
let mut t_1395: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1396: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1397: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1398: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1399: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1400: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1401: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1402: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1403: Tstd_Tuple2_5af82ece = Tstd_Tuple2_5af82ece::__nm_zero();
let mut t_1404: Tstrata_types_Result_af8d8444 = Tstrata_types_Result_af8d8444::__nm_zero();
let mut v_1405: Arc<Vec<Tstrata_kernel_dependencies_DependentId>> = Arc::new(Vec::new());
let mut t_1406: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1407: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1408: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_1409: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_1410: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1411: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1412: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1413: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_1414: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1415: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_1416: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_1417: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_1418: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_1419: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_1420: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_1421: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_1422: Arc<str> = Arc::<str>::from("");
let mut t_1423: Arc<str> = Arc::<str>::from("");
let mut t_1424: Arc<str> = Arc::<str>::from("");
let mut t_1425: Arc<str> = Arc::<str>::from("");
let mut t_1426: Arc<str> = Arc::<str>::from("");
let mut t_1427: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1428: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1429: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1430: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1431: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_1432: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1433: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1434: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1435: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_1436: Arc<str> = Arc::<str>::from("");
let mut t_1437: Arc<str> = Arc::<str>::from("");
let mut t_1438: Arc<str> = Arc::<str>::from("");
let mut t_1439: Arc<str> = Arc::<str>::from("");
let mut t_1440: Arc<str> = Arc::<str>::from("");
let mut t_1441: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1442: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1443: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1444: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1445: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_1446: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1447: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1448: Arc<str> = Arc::<str>::from("");
let mut t_1449: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_1450: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_1451: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_1452: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1453: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1454: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_1455: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1456: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1457: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1458: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_1459: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1460: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_1461: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1462: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1463: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1464: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut x_1465: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1466: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1467: Arc<str> = Arc::<str>::from("");
let mut t_1468: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_1469: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_1470: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_1471: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1472: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1473: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_1474: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1475: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1476: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_1477: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1478: Arc<str> = Arc::<str>::from("");
let mut t_1479: Arc<str> = Arc::<str>::from("");
let mut t_1480: Arc<str> = Arc::<str>::from("");
let mut t_1481: Arc<str> = Arc::<str>::from("");
let mut t_1482: Arc<str> = Arc::<str>::from("");
let mut t_1483: Arc<str> = Arc::<str>::from("");
let mut t_1484: Arc<str> = Arc::<str>::from("");
let mut t_1485: Arc<str> = Arc::<str>::from("");
let mut t_1486: Arc<str> = Arc::<str>::from("");
let mut t_1487: Arc<str> = Arc::<str>::from("");
let mut t_1488: Arc<str> = Arc::<str>::from("");
let mut t_1489: Arc<str> = Arc::<str>::from("");
let mut t_1490: Arc<str> = Arc::<str>::from("");
let mut t_1491: Arc<str> = Arc::<str>::from("");
let mut t_1492: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1493: Arc<str> = Arc::<str>::from("");
let mut t_1494: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1495: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_1496: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1497: Arc<str> = Arc::<str>::from("");
let mut t_1498: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1499: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1500: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_1501: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1502: Arc<str> = Arc::<str>::from("");
let mut t_1503: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1504: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1505: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1506: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1507: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_1508: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_1509: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1510: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_1511: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_1512: Tstrata_types_Result_e536e12a = Tstrata_types_Result_e536e12a::__nm_zero();
let mut v_1513: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_1514: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1515: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1516: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_1517: Arc<str> = Arc::<str>::from("");
let mut t_1518: Arc<str> = Arc::<str>::from("");
let mut t_1519: Arc<str> = Arc::<str>::from("");
let mut t_1520: Arc<str> = Arc::<str>::from("");
let mut t_1521: Arc<str> = Arc::<str>::from("");
let mut t_1522: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1523: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1524: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_1525: Arc<str> = Arc::<str>::from("");
let mut t_1526: u8 = 0u8;
let mut t_1527: u8 = 0u8;
let mut t_1528: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1529: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_1530: Tstd_Option_d492c3dc = Tstd_Option_d492c3dc::__nm_zero();
let mut t_1531: Tstd_Option_256324a5 = Tstd_Option_256324a5::__nm_zero();
let mut t_1532: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut x_1533: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_1534: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_1535: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_1536: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_1537: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1538: Arc<str> = Arc::<str>::from("");
let mut t_1539: Tstd_Map_59763ed2 = Tstd_Map_59763ed2::__nm_zero();
let mut t_1540: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut t_1541: Tstd_Option_e79a6ca2 = Tstd_Option_e79a6ca2::__nm_zero();
let mut t_1542: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1543: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_1544: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut t_1545: Tstd_Option_a1c65d1b = Tstd_Option_a1c65d1b::__nm_zero();
let mut t_1546: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut x_1547: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_1548: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1549: Arc<str> = Arc::<str>::from("");
let mut t_1550: Arc<str> = Arc::<str>::from("");
let mut t_1551: Arc<str> = Arc::<str>::from("");
let mut t_1552: Arc<str> = Arc::<str>::from("");
let mut t_1553: Arc<str> = Arc::<str>::from("");
let mut t_1554: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1555: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1556: Arc<str> = Arc::<str>::from("");
let mut t_1557: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_1558: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1559: Arc<str> = Arc::<str>::from("");
let mut v_1560: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_1561: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1562: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1563: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1564: Arc<str> = Arc::<str>::from("");
let mut t_1565: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1566: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1567: Arc<str> = Arc::<str>::from("");
let mut t_1568: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1569: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1570: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1571: Arc<str> = Arc::<str>::from("");
let mut t_1572: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1573: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1574: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1575: Arc<str> = Arc::<str>::from("");
let mut t_1576: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1577: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1578: Arc<str> = Arc::<str>::from("");
let mut t_1579: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1580: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1581: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1582: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_1583: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1584: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1585: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1586: Arc<str> = Arc::<str>::from("");
let mut t_1587: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1588: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1589: Arc<str> = Arc::<str>::from("");
let mut t_1590: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1591: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1592: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1593: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_1594: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1595: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1596: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1597: Arc<str> = Arc::<str>::from("");
let mut t_1598: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1599: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1600: Arc<str> = Arc::<str>::from("");
let mut t_1601: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1602: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1603: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1604: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_1605: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1606: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1607: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1608: Arc<str> = Arc::<str>::from("");
let mut t_1609: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1610: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1611: Arc<str> = Arc::<str>::from("");
let mut t_1612: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1613: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1614: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_1615: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_1616: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_1617: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut t_1618: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_1619: Arc<str> = Arc::<str>::from("");
let mut t_1620: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1621: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1622: Arc<str> = Arc::<str>::from("");
let mut t_1623: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_1624: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_1625: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_1626: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_3 = a0.f_1.clone();
t_4 = k_std_map_get_72d7be2b_u(t_2, t_3, v_0.clone());
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_5 = k_std_map_empty_709d5aea();
t_6 = k_std_map_empty_6209f230();
t_7 = Tstd_Option_477ee66a { v: Arc::new(__nm_Tstd_Option_477ee66a::C0) };
t_8 = Tstd_Option_e79a6ca2 { v: Arc::new(__nm_Tstd_Option_e79a6ca2::C0) };
t_9 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
t_10 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
t_11 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
t_12 = Tstd_Option_a1c65d1b { v: Arc::new(__nm_Tstd_Option_a1c65d1b::C0) };
t_13 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) };
r_15 = Tstrata_types_ObjectTypeDef { f_0: v_0.clone(), f_1: v_1, f_2: t_5, f_3: t_6, f_4: t_7, f_5: t_8, f_6: t_9, f_7: t_10, f_8: t_11, f_9: t_12, f_10: t_13 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_14 = __f0.clone();
r_15 = Tstrata_types_ObjectTypeDef { f_1: v_1, ..v_14 };
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_18 = a0.f_1.clone();
x_19 = k_std_map_insert_45005843_u(t_17, t_18, v_0.clone(), x_16);
t_20 = v_0.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("define object ")), &*(t_20));
t_22 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_21)) };
t_23 = a0.f_0.clone();
t_24 = a0.f_2.clone();
t_25 = a0.f_3.clone();
t_26 = a0.f_4.clone();
t_27 = a0.f_5.clone();
t_28 = a0.f_6.clone();
t_29 = a0.f_7.clone();
t_30 = a0.f_8.clone();
t_31 = a0.f_9.clone();
t_32 = a0.f_10.clone();
t_33 = a0.f_11.clone();
t_34 = a0.f_12.clone();
t_35 = a0.f_13.clone();
t_36 = a0.f_14.clone();
t_37 = a0.f_15.clone();
t_38 = a0.f_16.clone();
t_39 = a0.f_17.clone();
t_40 = a0.f_18.clone();
t_41 = a0.f_19.clone();
t_42 = a0.f_20.clone();
t_43 = a0.f_21.clone();
t_44 = a0.f_22.clone();
t_45 = a0.f_23.clone();
t_46 = a0.f_24.clone();
t_47 = Tstrata_types_TenantSchema { f_0: t_23, f_1: x_19, f_2: t_24, f_3: t_25, f_4: t_26, f_5: t_27, f_6: t_28, f_7: t_29, f_8: t_30, f_9: t_31, f_10: t_32, f_11: t_33, f_12: t_34, f_13: t_35, f_14: t_36, f_15: t_37, f_16: t_38, f_17: t_39, f_18: t_40, f_19: t_41, f_20: t_42, f_21: t_43, f_22: t_44, f_23: t_45, f_24: t_46 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_22, f_1: t_47 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
t_50 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_48.clone());
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_51 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_53 = v_51.f_2.clone();
t_54 = v_49.f_0.clone();
x_55 = k_std_map_get_57f6cd71_u(t_52, t_53, t_54);
t_56 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_57 = v_51.f_2.clone();
t_58 = v_49.f_0.clone();
x_59 = k_std_map_insert_26864234_u(t_56, t_57, t_58, v_49.clone());
t_60 = v_51.f_0.clone();
t_61 = v_51.f_1.clone();
t_62 = v_51.f_3.clone();
t_63 = v_51.f_4.clone();
t_64 = v_51.f_5.clone();
t_65 = v_51.f_6.clone();
t_66 = v_51.f_7.clone();
t_67 = v_51.f_8.clone();
t_68 = v_51.f_9.clone();
t_69 = v_51.f_10.clone();
x_70 = Tstrata_types_ObjectTypeDef { f_0: t_60, f_1: t_61, f_2: x_59, f_3: t_62, f_4: t_63, f_5: t_64, f_6: t_65, f_7: t_66, f_8: t_67, f_9: t_68, f_10: t_69 };
x_71 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_48.clone(), x_70);
{ let __nm_s = x_55;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_72 = v_48.f_0.clone();
t_73 = __nm_cat(&*(Arc::<str>::from("define field ")), &*(t_72));
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(".")));
t_75 = v_49.f_0.clone();
t_76 = t_75.f_0.clone();
r_83 = __nm_cat(&*(t_74), &*(t_76));
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_77 = __f0.clone();
t_78 = v_48.f_0.clone();
t_79 = __nm_cat(&*(Arc::<str>::from("redefine field ")), &*(t_78));
t_80 = __nm_cat(&*(t_79), &*(Arc::<str>::from(".")));
t_81 = v_49.f_0.clone();
t_82 = t_81.f_0.clone();
r_83 = __nm_cat(&*(t_80), &*(t_82));
}
_ => {
__nm_trap();
}
}
}
t_84 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(r_83)) };
r_87 = Tstd_Tuple2_19b4253f { f_0: t_84, f_1: x_71 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_85 = __f0.clone();
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_85)) };
r_87 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_87;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
v_90 = __f2.clone();
v_91 = __f3.clone();
v_92 = __f4.clone();
v_93 = __f5.clone();
t_94 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_88.clone());
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_95 = __f0.clone();
t_96 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C4(v_91.clone(), v_92)) };
t_97 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_98 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
t_99 = Tstd_Option_d492c3dc { v: Arc::new(__nm_Tstd_Option_d492c3dc::C0) };
t_100 = Tstd_Option_256324a5 { v: Arc::new(__nm_Tstd_Option_256324a5::C0) };
t_101 = Tstd_Option_28e54c83 { v: Arc::new(__nm_Tstd_Option_28e54c83::C0) };
x_102 = Tstrata_types_FieldDef { f_0: v_89.clone(), f_1: v_90, f_2: t_96, f_3: v_93, f_4: 0u8, f_5: t_97, f_6: t_98, f_7: t_99, f_8: t_100, f_9: t_101 };
t_103 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_104 = v_95.f_2.clone();
x_105 = k_std_map_insert_26864234_u(t_103, t_104, v_89.clone(), x_102);
t_106 = v_95.f_0.clone();
t_107 = v_95.f_1.clone();
t_108 = v_95.f_3.clone();
t_109 = v_95.f_4.clone();
t_110 = v_95.f_5.clone();
t_111 = v_95.f_6.clone();
t_112 = v_95.f_7.clone();
t_113 = v_95.f_8.clone();
t_114 = v_95.f_9.clone();
t_115 = v_95.f_10.clone();
x_116 = Tstrata_types_ObjectTypeDef { f_0: t_106, f_1: t_107, f_2: x_105, f_3: t_108, f_4: t_109, f_5: t_110, f_6: t_111, f_7: t_112, f_8: t_113, f_9: t_114, f_10: t_115 };
x_117 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_88.clone(), x_116);
t_118 = v_88.f_0.clone();
t_119 = __nm_cat(&*(Arc::<str>::from("define relationship ")), &*(t_118));
t_120 = __nm_cat(&*(t_119), &*(Arc::<str>::from(".")));
t_121 = v_89.f_0.clone();
t_122 = __nm_cat(&*(t_120), &*(t_121));
t_123 = __nm_cat(&*(t_122), &*(Arc::<str>::from(" -> ")));
t_124 = v_91.f_0.clone();
t_125 = __nm_cat(&*(t_123), &*(t_124));
t_126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_125)) };
r_129 = Tstd_Tuple2_19b4253f { f_0: t_126, f_1: x_117 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_127 = __f0.clone();
t_128 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_127)) };
r_129 = Tstd_Tuple2_19b4253f { f_0: t_128, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_129;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_130 = __f0.clone();
v_131 = __f1.clone();
t_132 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_130.clone());
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_133 = __f0.clone();
t_134 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_135 = v_133.f_2.clone();
t_136 = k_std_map_get_57f6cd71_u(t_134, t_135, v_131.clone());
{ let __nm_s = t_136;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_137 = v_130.f_0.clone();
t_138 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_137));
t_139 = __nm_cat(&*(t_138), &*(Arc::<str>::from(".")));
t_140 = v_131.f_0.clone();
t_141 = __nm_cat(&*(t_139), &*(t_140));
t_142 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_141)) };
r_165 = Tstd_Tuple2_19b4253f { f_0: t_142, f_1: a0 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_143 = __f0.clone();
t_144 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_145 = v_133.f_2.clone();
x_146 = k_std_map_remove_d05eee02_u(t_144, t_145, v_131.clone());
t_147 = v_133.f_0.clone();
t_148 = v_133.f_1.clone();
t_149 = v_133.f_3.clone();
t_150 = v_133.f_4.clone();
t_151 = v_133.f_5.clone();
t_152 = v_133.f_6.clone();
t_153 = v_133.f_7.clone();
t_154 = v_133.f_8.clone();
t_155 = v_133.f_9.clone();
t_156 = v_133.f_10.clone();
x_157 = Tstrata_types_ObjectTypeDef { f_0: t_147, f_1: t_148, f_2: x_146, f_3: t_149, f_4: t_150, f_5: t_151, f_6: t_152, f_7: t_153, f_8: t_154, f_9: t_155, f_10: t_156 };
x_158 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_130.clone(), x_157);
t_159 = v_130.f_0.clone();
t_160 = __nm_cat(&*(Arc::<str>::from("remove field ")), &*(t_159));
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(".")));
t_162 = v_131.f_0.clone();
t_163 = __nm_cat(&*(t_161), &*(t_162));
t_164 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_163)) };
r_165 = Tstd_Tuple2_19b4253f { f_0: t_164, f_1: x_158 };
}
_ => {
__nm_trap();
}
}
}
r_168 = r_165;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_166 = __f0.clone();
t_167 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_166)) };
r_168 = Tstd_Tuple2_19b4253f { f_0: t_167, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_168;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_169 = __f0.clone();
v_170 = __f1.clone();
t_171 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_169.clone());
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_172 = __f0.clone();
t_173 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_174 = v_172.f_3.clone();
t_175 = v_170.f_0.clone();
x_176 = k_std_map_insert_80dcbb37_u(t_173, t_174, t_175, v_170.clone());
t_177 = v_172.f_0.clone();
t_178 = v_172.f_1.clone();
t_179 = v_172.f_2.clone();
t_180 = v_172.f_4.clone();
t_181 = v_172.f_5.clone();
t_182 = v_172.f_6.clone();
t_183 = v_172.f_7.clone();
t_184 = v_172.f_8.clone();
t_185 = v_172.f_9.clone();
t_186 = v_172.f_10.clone();
x_187 = Tstrata_types_ObjectTypeDef { f_0: t_177, f_1: t_178, f_2: t_179, f_3: x_176, f_4: t_180, f_5: t_181, f_6: t_182, f_7: t_183, f_8: t_184, f_9: t_185, f_10: t_186 };
x_188 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_169.clone(), x_187);
t_189 = v_169.f_0.clone();
t_190 = __nm_cat(&*(Arc::<str>::from("define constraint ")), &*(t_189));
t_191 = __nm_cat(&*(t_190), &*(Arc::<str>::from(".")));
t_192 = v_170.f_0.clone();
t_193 = t_192.f_0.clone();
t_194 = __nm_cat(&*(t_191), &*(t_193));
t_195 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_194)) };
r_198 = Tstd_Tuple2_19b4253f { f_0: t_195, f_1: x_188 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_196 = __f0.clone();
t_197 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_196)) };
r_198 = Tstd_Tuple2_19b4253f { f_0: t_197, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_198;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_199 = __f0.clone();
v_200 = __f1.clone();
t_201 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_199.clone());
{ let __nm_s = t_201;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_202 = __f0.clone();
t_203 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_204 = v_202.f_3.clone();
t_205 = k_std_map_has_30de03b5_u(t_203, t_204, v_200.clone());
if (t_205) != 0 {
t_206 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_207 = v_202.f_3.clone();
x_208 = k_std_map_remove_86c1510a_u(t_206, t_207, v_200.clone());
t_209 = v_202.f_0.clone();
t_210 = v_202.f_1.clone();
t_211 = v_202.f_2.clone();
t_212 = v_202.f_4.clone();
t_213 = v_202.f_5.clone();
t_214 = v_202.f_6.clone();
t_215 = v_202.f_7.clone();
t_216 = v_202.f_8.clone();
t_217 = v_202.f_9.clone();
t_218 = v_202.f_10.clone();
x_219 = Tstrata_types_ObjectTypeDef { f_0: t_209, f_1: t_210, f_2: t_211, f_3: x_208, f_4: t_212, f_5: t_213, f_6: t_214, f_7: t_215, f_8: t_216, f_9: t_217, f_10: t_218 };
x_220 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_199.clone(), x_219);
t_221 = v_199.f_0.clone();
t_222 = __nm_cat(&*(Arc::<str>::from("remove constraint ")), &*(t_221));
t_223 = __nm_cat(&*(t_222), &*(Arc::<str>::from(".")));
t_224 = v_200.f_0.clone();
t_225 = __nm_cat(&*(t_223), &*(t_224));
t_226 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_225)) };
r_233 = Tstd_Tuple2_19b4253f { f_0: t_226, f_1: x_220 };
} else {
t_227 = v_199.f_0.clone();
t_228 = __nm_cat(&*(Arc::<str>::from("no constraint ")), &*(t_227));
t_229 = __nm_cat(&*(t_228), &*(Arc::<str>::from(".")));
t_230 = v_200.f_0.clone();
t_231 = __nm_cat(&*(t_229), &*(t_230));
t_232 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_231)) };
r_233 = Tstd_Tuple2_19b4253f { f_0: t_232, f_1: a0 };
}
r_236 = r_233;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_234 = __f0.clone();
t_235 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_234)) };
r_236 = Tstd_Tuple2_19b4253f { f_0: t_235, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_236;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_237 = __f0.clone();
t_238 = v_237.f_0.clone();
t_239 = k_strata_kernel_types_public_role_c2db6245(0u8);
t_240 = k_strata_types_RoleId_eq_72a603d0_u(t_238, t_239);
t_241 = v_237.f_0.clone();
t_242 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_243 = k_strata_types_RoleId_eq_72a603d0_u(t_241, t_242);
t_244 = ((t_240) | (t_243));
if (t_244) != 0 {
t_245 = v_237.f_0.clone();
t_246 = t_245.f_0.clone();
t_247 = __nm_cat(&*(t_246), &*(Arc::<str>::from(" is built in")));
t_248 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_247)) };
r_282 = Tstd_Tuple2_19b4253f { f_0: t_248, f_1: a0 };
} else {
t_249 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_250 = a0.f_2.clone();
t_251 = v_237.f_0.clone();
x_252 = k_std_map_insert_db10e161_u(t_249, t_250, t_251, v_237.clone());
t_253 = v_237.f_0.clone();
t_254 = t_253.f_0.clone();
t_255 = __nm_cat(&*(Arc::<str>::from("define role ")), &*(t_254));
t_256 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_255)) };
t_257 = a0.f_0.clone();
t_258 = a0.f_1.clone();
t_259 = a0.f_3.clone();
t_260 = a0.f_4.clone();
t_261 = a0.f_5.clone();
t_262 = a0.f_6.clone();
t_263 = a0.f_7.clone();
t_264 = a0.f_8.clone();
t_265 = a0.f_9.clone();
t_266 = a0.f_10.clone();
t_267 = a0.f_11.clone();
t_268 = a0.f_12.clone();
t_269 = a0.f_13.clone();
t_270 = a0.f_14.clone();
t_271 = a0.f_15.clone();
t_272 = a0.f_16.clone();
t_273 = a0.f_17.clone();
t_274 = a0.f_18.clone();
t_275 = a0.f_19.clone();
t_276 = a0.f_20.clone();
t_277 = a0.f_21.clone();
t_278 = a0.f_22.clone();
t_279 = a0.f_23.clone();
t_280 = a0.f_24.clone();
t_281 = Tstrata_types_TenantSchema { f_0: t_257, f_1: t_258, f_2: x_252, f_3: t_259, f_4: t_260, f_5: t_261, f_6: t_262, f_7: t_263, f_8: t_264, f_9: t_265, f_10: t_266, f_11: t_267, f_12: t_268, f_13: t_269, f_14: t_270, f_15: t_271, f_16: t_272, f_17: t_273, f_18: t_274, f_19: t_275, f_20: t_276, f_21: t_277, f_22: t_278, f_23: t_279, f_24: t_280 };
r_282 = Tstd_Tuple2_19b4253f { f_0: t_256, f_1: t_281 };
}
r_1626 = r_282;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_283 = __f0.clone();
v_284 = __f1.clone();
t_285 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_286 = a0.f_2.clone();
t_287 = k_std_map_has_17017063_u(t_285, t_286, v_283.clone());
if (t_287) != 0 {
t_288 = v_283.f_0.clone();
t_289 = __nm_cat(&*(Arc::<str>::from("define permissions of role ")), &*(t_288));
t_290 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_289)) };
t_291 = k_strata_kernel_schema_TenantSchema_set_ro_2ac51eba_u(a0, v_283, v_284);
r_295 = Tstd_Tuple2_19b4253f { f_0: t_290, f_1: t_291 };
} else {
t_292 = v_283.f_0.clone();
t_293 = __nm_cat(&*(Arc::<str>::from("no role ")), &*(t_292));
t_294 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_293)) };
r_295 = Tstd_Tuple2_19b4253f { f_0: t_294, f_1: a0 };
}
r_1626 = r_295;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_296 = __f0.clone();
t_297 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_298 = a0.f_6.clone();
t_299 = v_296.f_0.clone();
x_300 = k_std_map_insert_aa836071_u(t_297, t_298, t_299, v_296.clone());
t_301 = v_296.f_0.clone();
t_302 = t_301.f_0.clone();
t_303 = __nm_cat(&*(Arc::<str>::from("define policy ")), &*(t_302));
t_304 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_303)) };
t_305 = a0.f_0.clone();
t_306 = a0.f_1.clone();
t_307 = a0.f_2.clone();
t_308 = a0.f_3.clone();
t_309 = a0.f_4.clone();
t_310 = a0.f_5.clone();
t_311 = a0.f_7.clone();
t_312 = a0.f_8.clone();
t_313 = a0.f_9.clone();
t_314 = a0.f_10.clone();
t_315 = a0.f_11.clone();
t_316 = a0.f_12.clone();
t_317 = a0.f_13.clone();
t_318 = a0.f_14.clone();
t_319 = a0.f_15.clone();
t_320 = a0.f_16.clone();
t_321 = a0.f_17.clone();
t_322 = a0.f_18.clone();
t_323 = a0.f_19.clone();
t_324 = a0.f_20.clone();
t_325 = a0.f_21.clone();
t_326 = a0.f_22.clone();
t_327 = a0.f_23.clone();
t_328 = a0.f_24.clone();
t_329 = Tstrata_types_TenantSchema { f_0: t_305, f_1: t_306, f_2: t_307, f_3: t_308, f_4: t_309, f_5: t_310, f_6: x_300, f_7: t_311, f_8: t_312, f_9: t_313, f_10: t_314, f_11: t_315, f_12: t_316, f_13: t_317, f_14: t_318, f_15: t_319, f_16: t_320, f_17: t_321, f_18: t_322, f_19: t_323, f_20: t_324, f_21: t_325, f_22: t_326, f_23: t_327, f_24: t_328 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_304, f_1: t_329 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_330 = __f0.clone();
t_331 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_332 = a0.f_6.clone();
t_333 = k_std_map_has_de378564_u(t_331, t_332, v_330.clone());
if (t_333) != 0 {
t_334 = v_330.f_0.clone();
t_335 = __nm_cat(&*(Arc::<str>::from("remove policy ")), &*(t_334));
t_336 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_335)) };
t_337 = a0.f_0.clone();
t_338 = a0.f_1.clone();
t_339 = a0.f_2.clone();
t_340 = a0.f_3.clone();
t_341 = a0.f_4.clone();
t_342 = a0.f_5.clone();
t_343 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_344 = a0.f_6.clone();
t_345 = k_std_map_remove_fc451507_u(t_343, t_344, v_330);
t_346 = a0.f_7.clone();
t_347 = a0.f_8.clone();
t_348 = a0.f_9.clone();
t_349 = a0.f_10.clone();
t_350 = a0.f_11.clone();
t_351 = a0.f_12.clone();
t_352 = a0.f_13.clone();
t_353 = a0.f_14.clone();
t_354 = a0.f_15.clone();
t_355 = a0.f_16.clone();
t_356 = a0.f_17.clone();
t_357 = a0.f_18.clone();
t_358 = a0.f_19.clone();
t_359 = a0.f_20.clone();
t_360 = a0.f_21.clone();
t_361 = a0.f_22.clone();
t_362 = a0.f_23.clone();
t_363 = a0.f_24.clone();
t_364 = Tstrata_types_TenantSchema { f_0: t_337, f_1: t_338, f_2: t_339, f_3: t_340, f_4: t_341, f_5: t_342, f_6: t_345, f_7: t_346, f_8: t_347, f_9: t_348, f_10: t_349, f_11: t_350, f_12: t_351, f_13: t_352, f_14: t_353, f_15: t_354, f_16: t_355, f_17: t_356, f_18: t_357, f_19: t_358, f_20: t_359, f_21: t_360, f_22: t_361, f_23: t_362, f_24: t_363 };
r_368 = Tstd_Tuple2_19b4253f { f_0: t_336, f_1: t_364 };
} else {
t_365 = v_330.f_0.clone();
t_366 = __nm_cat(&*(Arc::<str>::from("no policy ")), &*(t_365));
t_367 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_366)) };
r_368 = Tstd_Tuple2_19b4253f { f_0: t_367, f_1: a0 };
}
r_1626 = r_368;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_369 = __f0.clone();
t_370 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_371 = a0.f_7.clone();
t_372 = v_369.f_0.clone();
x_373 = k_std_map_insert_55485417_u(t_370, t_371, t_372, v_369.clone());
t_374 = v_369.f_0.clone();
t_375 = t_374.f_0.clone();
t_376 = __nm_cat(&*(Arc::<str>::from("define workflow ")), &*(t_375));
t_377 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_376)) };
t_378 = a0.f_0.clone();
t_379 = a0.f_1.clone();
t_380 = a0.f_2.clone();
t_381 = a0.f_3.clone();
t_382 = a0.f_4.clone();
t_383 = a0.f_5.clone();
t_384 = a0.f_6.clone();
t_385 = a0.f_8.clone();
t_386 = a0.f_9.clone();
t_387 = a0.f_10.clone();
t_388 = a0.f_11.clone();
t_389 = a0.f_12.clone();
t_390 = a0.f_13.clone();
t_391 = a0.f_14.clone();
t_392 = a0.f_15.clone();
t_393 = a0.f_16.clone();
t_394 = a0.f_17.clone();
t_395 = a0.f_18.clone();
t_396 = a0.f_19.clone();
t_397 = a0.f_20.clone();
t_398 = a0.f_21.clone();
t_399 = a0.f_22.clone();
t_400 = a0.f_23.clone();
t_401 = a0.f_24.clone();
t_402 = Tstrata_types_TenantSchema { f_0: t_378, f_1: t_379, f_2: t_380, f_3: t_381, f_4: t_382, f_5: t_383, f_6: t_384, f_7: x_373, f_8: t_385, f_9: t_386, f_10: t_387, f_11: t_388, f_12: t_389, f_13: t_390, f_14: t_391, f_15: t_392, f_16: t_393, f_17: t_394, f_18: t_395, f_19: t_396, f_20: t_397, f_21: t_398, f_22: t_399, f_23: t_400, f_24: t_401 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_377, f_1: t_402 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_403 = __f0.clone();
t_404 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_405 = a0.f_7.clone();
t_406 = k_std_map_has_7cb01060_u(t_404, t_405, v_403.clone());
if (t_406) != 0 {
t_407 = v_403.f_0.clone();
t_408 = __nm_cat(&*(Arc::<str>::from("remove workflow ")), &*(t_407));
t_409 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_408)) };
t_410 = a0.f_0.clone();
t_411 = a0.f_1.clone();
t_412 = a0.f_2.clone();
t_413 = a0.f_3.clone();
t_414 = a0.f_4.clone();
t_415 = a0.f_5.clone();
t_416 = a0.f_6.clone();
t_417 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_418 = a0.f_7.clone();
t_419 = k_std_map_remove_42f33e69_u(t_417, t_418, v_403);
t_420 = a0.f_8.clone();
t_421 = a0.f_9.clone();
t_422 = a0.f_10.clone();
t_423 = a0.f_11.clone();
t_424 = a0.f_12.clone();
t_425 = a0.f_13.clone();
t_426 = a0.f_14.clone();
t_427 = a0.f_15.clone();
t_428 = a0.f_16.clone();
t_429 = a0.f_17.clone();
t_430 = a0.f_18.clone();
t_431 = a0.f_19.clone();
t_432 = a0.f_20.clone();
t_433 = a0.f_21.clone();
t_434 = a0.f_22.clone();
t_435 = a0.f_23.clone();
t_436 = a0.f_24.clone();
t_437 = Tstrata_types_TenantSchema { f_0: t_410, f_1: t_411, f_2: t_412, f_3: t_413, f_4: t_414, f_5: t_415, f_6: t_416, f_7: t_419, f_8: t_420, f_9: t_421, f_10: t_422, f_11: t_423, f_12: t_424, f_13: t_425, f_14: t_426, f_15: t_427, f_16: t_428, f_17: t_429, f_18: t_430, f_19: t_431, f_20: t_432, f_21: t_433, f_22: t_434, f_23: t_435, f_24: t_436 };
r_441 = Tstd_Tuple2_19b4253f { f_0: t_409, f_1: t_437 };
} else {
t_438 = v_403.f_0.clone();
t_439 = __nm_cat(&*(Arc::<str>::from("no workflow ")), &*(t_438));
t_440 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_439)) };
r_441 = Tstd_Tuple2_19b4253f { f_0: t_440, f_1: a0 };
}
r_1626 = r_441;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_442 = __f0.clone();
t_443 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_444 = a0.f_8.clone();
t_445 = v_442.f_0.clone();
x_446 = k_std_map_insert_484331b6_u(t_443, t_444, t_445, v_442.clone());
t_447 = v_442.f_0.clone();
t_448 = t_447.f_0.clone();
t_449 = __nm_cat(&*(Arc::<str>::from("define query ")), &*(t_448));
t_450 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_449)) };
t_451 = a0.f_0.clone();
t_452 = a0.f_1.clone();
t_453 = a0.f_2.clone();
t_454 = a0.f_3.clone();
t_455 = a0.f_4.clone();
t_456 = a0.f_5.clone();
t_457 = a0.f_6.clone();
t_458 = a0.f_7.clone();
t_459 = a0.f_9.clone();
t_460 = a0.f_10.clone();
t_461 = a0.f_11.clone();
t_462 = a0.f_12.clone();
t_463 = a0.f_13.clone();
t_464 = a0.f_14.clone();
t_465 = a0.f_15.clone();
t_466 = a0.f_16.clone();
t_467 = a0.f_17.clone();
t_468 = a0.f_18.clone();
t_469 = a0.f_19.clone();
t_470 = a0.f_20.clone();
t_471 = a0.f_21.clone();
t_472 = a0.f_22.clone();
t_473 = a0.f_23.clone();
t_474 = a0.f_24.clone();
t_475 = Tstrata_types_TenantSchema { f_0: t_451, f_1: t_452, f_2: t_453, f_3: t_454, f_4: t_455, f_5: t_456, f_6: t_457, f_7: t_458, f_8: x_446, f_9: t_459, f_10: t_460, f_11: t_461, f_12: t_462, f_13: t_463, f_14: t_464, f_15: t_465, f_16: t_466, f_17: t_467, f_18: t_468, f_19: t_469, f_20: t_470, f_21: t_471, f_22: t_472, f_23: t_473, f_24: t_474 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_450, f_1: t_475 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_476 = __f0.clone();
t_477 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_478 = a0.f_8.clone();
t_479 = k_std_map_has_68c960c3_u(t_477, t_478, v_476.clone());
if (t_479) != 0 {
t_480 = v_476.f_0.clone();
t_481 = __nm_cat(&*(Arc::<str>::from("remove query ")), &*(t_480));
t_482 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_481)) };
t_483 = a0.f_0.clone();
t_484 = a0.f_1.clone();
t_485 = a0.f_2.clone();
t_486 = a0.f_3.clone();
t_487 = a0.f_4.clone();
t_488 = a0.f_5.clone();
t_489 = a0.f_6.clone();
t_490 = a0.f_7.clone();
t_491 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_492 = a0.f_8.clone();
t_493 = k_std_map_remove_efe48f0d_u(t_491, t_492, v_476);
t_494 = a0.f_9.clone();
t_495 = a0.f_10.clone();
t_496 = a0.f_11.clone();
t_497 = a0.f_12.clone();
t_498 = a0.f_13.clone();
t_499 = a0.f_14.clone();
t_500 = a0.f_15.clone();
t_501 = a0.f_16.clone();
t_502 = a0.f_17.clone();
t_503 = a0.f_18.clone();
t_504 = a0.f_19.clone();
t_505 = a0.f_20.clone();
t_506 = a0.f_21.clone();
t_507 = a0.f_22.clone();
t_508 = a0.f_23.clone();
t_509 = a0.f_24.clone();
t_510 = Tstrata_types_TenantSchema { f_0: t_483, f_1: t_484, f_2: t_485, f_3: t_486, f_4: t_487, f_5: t_488, f_6: t_489, f_7: t_490, f_8: t_493, f_9: t_494, f_10: t_495, f_11: t_496, f_12: t_497, f_13: t_498, f_14: t_499, f_15: t_500, f_16: t_501, f_17: t_502, f_18: t_503, f_19: t_504, f_20: t_505, f_21: t_506, f_22: t_507, f_23: t_508, f_24: t_509 };
r_514 = Tstd_Tuple2_19b4253f { f_0: t_482, f_1: t_510 };
} else {
t_511 = v_476.f_0.clone();
t_512 = __nm_cat(&*(Arc::<str>::from("no query ")), &*(t_511));
t_513 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_512)) };
r_514 = Tstd_Tuple2_19b4253f { f_0: t_513, f_1: a0 };
}
r_1626 = r_514;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_515 = __f0.clone();
t_516 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_517 = a0.f_9.clone();
t_518 = v_515.f_0.clone();
x_519 = k_std_map_insert_7a2e7165_u(t_516, t_517, t_518, v_515.clone());
t_520 = v_515.f_0.clone();
t_521 = t_520.f_0.clone();
t_522 = __nm_cat(&*(Arc::<str>::from("define view ")), &*(t_521));
t_523 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_522)) };
t_524 = a0.f_0.clone();
t_525 = a0.f_1.clone();
t_526 = a0.f_2.clone();
t_527 = a0.f_3.clone();
t_528 = a0.f_4.clone();
t_529 = a0.f_5.clone();
t_530 = a0.f_6.clone();
t_531 = a0.f_7.clone();
t_532 = a0.f_8.clone();
t_533 = a0.f_10.clone();
t_534 = a0.f_11.clone();
t_535 = a0.f_12.clone();
t_536 = a0.f_13.clone();
t_537 = a0.f_14.clone();
t_538 = a0.f_15.clone();
t_539 = a0.f_16.clone();
t_540 = a0.f_17.clone();
t_541 = a0.f_18.clone();
t_542 = a0.f_19.clone();
t_543 = a0.f_20.clone();
t_544 = a0.f_21.clone();
t_545 = a0.f_22.clone();
t_546 = a0.f_23.clone();
t_547 = a0.f_24.clone();
t_548 = Tstrata_types_TenantSchema { f_0: t_524, f_1: t_525, f_2: t_526, f_3: t_527, f_4: t_528, f_5: t_529, f_6: t_530, f_7: t_531, f_8: t_532, f_9: x_519, f_10: t_533, f_11: t_534, f_12: t_535, f_13: t_536, f_14: t_537, f_15: t_538, f_16: t_539, f_17: t_540, f_18: t_541, f_19: t_542, f_20: t_543, f_21: t_544, f_22: t_545, f_23: t_546, f_24: t_547 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_523, f_1: t_548 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_549 = __f0.clone();
t_550 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_551 = a0.f_9.clone();
t_552 = k_std_map_has_eacd6021_u(t_550, t_551, v_549.clone());
if (t_552) != 0 {
t_553 = v_549.f_0.clone();
t_554 = __nm_cat(&*(Arc::<str>::from("remove view ")), &*(t_553));
t_555 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_554)) };
t_556 = a0.f_0.clone();
t_557 = a0.f_1.clone();
t_558 = a0.f_2.clone();
t_559 = a0.f_3.clone();
t_560 = a0.f_4.clone();
t_561 = a0.f_5.clone();
t_562 = a0.f_6.clone();
t_563 = a0.f_7.clone();
t_564 = a0.f_8.clone();
t_565 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_566 = a0.f_9.clone();
t_567 = k_std_map_remove_bd8bf77f_u(t_565, t_566, v_549);
t_568 = a0.f_10.clone();
t_569 = a0.f_11.clone();
t_570 = a0.f_12.clone();
t_571 = a0.f_13.clone();
t_572 = a0.f_14.clone();
t_573 = a0.f_15.clone();
t_574 = a0.f_16.clone();
t_575 = a0.f_17.clone();
t_576 = a0.f_18.clone();
t_577 = a0.f_19.clone();
t_578 = a0.f_20.clone();
t_579 = a0.f_21.clone();
t_580 = a0.f_22.clone();
t_581 = a0.f_23.clone();
t_582 = a0.f_24.clone();
t_583 = Tstrata_types_TenantSchema { f_0: t_556, f_1: t_557, f_2: t_558, f_3: t_559, f_4: t_560, f_5: t_561, f_6: t_562, f_7: t_563, f_8: t_564, f_9: t_567, f_10: t_568, f_11: t_569, f_12: t_570, f_13: t_571, f_14: t_572, f_15: t_573, f_16: t_574, f_17: t_575, f_18: t_576, f_19: t_577, f_20: t_578, f_21: t_579, f_22: t_580, f_23: t_581, f_24: t_582 };
r_587 = Tstd_Tuple2_19b4253f { f_0: t_555, f_1: t_583 };
} else {
t_584 = v_549.f_0.clone();
t_585 = __nm_cat(&*(Arc::<str>::from("no view ")), &*(t_584));
t_586 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_585)) };
r_587 = Tstd_Tuple2_19b4253f { f_0: t_586, f_1: a0 };
}
r_1626 = r_587;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_588 = __f0.clone();
t_589 = a0.f_10.clone();
{ let __nm_s = t_589;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
t_590 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_591 = k_std_map_empty_2954f082();
t_592 = v_588.f_0.clone();
t_593 = k_std_map_insert_c0c5a642_u(t_590, t_591, t_592, v_588.clone());
r_598 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(t_593)) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_594 = __f0.clone();
t_595 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_596 = v_588.f_0.clone();
t_597 = k_std_map_insert_c0c5a642_u(t_595, v_594, t_596, v_588.clone());
r_598 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(t_597)) };
}
_ => {
__nm_trap();
}
}
}
x_599 = r_598;
t_600 = v_588.f_0.clone();
t_601 = t_600.f_0.clone();
t_602 = __nm_cat(&*(Arc::<str>::from("define trigger ")), &*(t_601));
t_603 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_602)) };
t_604 = a0.f_0.clone();
t_605 = a0.f_1.clone();
t_606 = a0.f_2.clone();
t_607 = a0.f_3.clone();
t_608 = a0.f_4.clone();
t_609 = a0.f_5.clone();
t_610 = a0.f_6.clone();
t_611 = a0.f_7.clone();
t_612 = a0.f_8.clone();
t_613 = a0.f_9.clone();
t_614 = a0.f_11.clone();
t_615 = a0.f_12.clone();
t_616 = a0.f_13.clone();
t_617 = a0.f_14.clone();
t_618 = a0.f_15.clone();
t_619 = a0.f_16.clone();
t_620 = a0.f_17.clone();
t_621 = a0.f_18.clone();
t_622 = a0.f_19.clone();
t_623 = a0.f_20.clone();
t_624 = a0.f_21.clone();
t_625 = a0.f_22.clone();
t_626 = a0.f_23.clone();
t_627 = a0.f_24.clone();
t_628 = Tstrata_types_TenantSchema { f_0: t_604, f_1: t_605, f_2: t_606, f_3: t_607, f_4: t_608, f_5: t_609, f_6: t_610, f_7: t_611, f_8: t_612, f_9: t_613, f_10: x_599, f_11: t_614, f_12: t_615, f_13: t_616, f_14: t_617, f_15: t_618, f_16: t_619, f_17: t_620, f_18: t_621, f_19: t_622, f_20: t_623, f_21: t_624, f_22: t_625, f_23: t_626, f_24: t_627 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_603, f_1: t_628 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_629 = __f0.clone();
t_630 = a0.f_10.clone();
{ let __nm_s = t_630;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_633 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_631 = __f0.clone();
t_632 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
r_633 = k_std_map_get_09e8d271_u(t_632, v_631, v_629.clone());
}
_ => {
__nm_trap();
}
}
}
x_634 = r_633;
t_635 = a0.f_10.clone();
{ let __nm_s = t_635;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_643 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_636 = __f0.clone();
t_637 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
x_638 = k_std_map_remove_9b64e575_u(t_637, v_636, v_629.clone());
t_639 = k_std_map_size_8d6fbd6d(x_638.clone());
t_640 = Big::S(0i64);
t_641 = __nm_beq(t_639, t_640);
if (t_641) != 0 {
r_642 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) };
} else {
r_642 = Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C1(x_638)) };
}
r_643 = r_642;
}
_ => {
__nm_trap();
}
}
}
x_644 = r_643;
{ let __nm_s = x_634;
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
t_645 = v_629.f_0.clone();
t_646 = __nm_cat(&*(Arc::<str>::from("no trigger ")), &*(t_645));
t_647 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_646)) };
t_648 = a0.f_0.clone();
t_649 = a0.f_1.clone();
t_650 = a0.f_2.clone();
t_651 = a0.f_3.clone();
t_652 = a0.f_4.clone();
t_653 = a0.f_5.clone();
t_654 = a0.f_6.clone();
t_655 = a0.f_7.clone();
t_656 = a0.f_8.clone();
t_657 = a0.f_9.clone();
t_658 = a0.f_11.clone();
t_659 = a0.f_12.clone();
t_660 = a0.f_13.clone();
t_661 = a0.f_14.clone();
t_662 = a0.f_15.clone();
t_663 = a0.f_16.clone();
t_664 = a0.f_17.clone();
t_665 = a0.f_18.clone();
t_666 = a0.f_19.clone();
t_667 = a0.f_20.clone();
t_668 = a0.f_21.clone();
t_669 = a0.f_22.clone();
t_670 = a0.f_23.clone();
t_671 = a0.f_24.clone();
t_672 = Tstrata_types_TenantSchema { f_0: t_648, f_1: t_649, f_2: t_650, f_3: t_651, f_4: t_652, f_5: t_653, f_6: t_654, f_7: t_655, f_8: t_656, f_9: t_657, f_10: x_644, f_11: t_658, f_12: t_659, f_13: t_660, f_14: t_661, f_15: t_662, f_16: t_663, f_17: t_664, f_18: t_665, f_19: t_666, f_20: t_667, f_21: t_668, f_22: t_669, f_23: t_670, f_24: t_671 };
r_702 = Tstd_Tuple2_19b4253f { f_0: t_647, f_1: t_672 };
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_673 = __f0.clone();
t_674 = v_629.f_0.clone();
t_675 = __nm_cat(&*(Arc::<str>::from("remove trigger ")), &*(t_674));
t_676 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_675)) };
t_677 = a0.f_0.clone();
t_678 = a0.f_1.clone();
t_679 = a0.f_2.clone();
t_680 = a0.f_3.clone();
t_681 = a0.f_4.clone();
t_682 = a0.f_5.clone();
t_683 = a0.f_6.clone();
t_684 = a0.f_7.clone();
t_685 = a0.f_8.clone();
t_686 = a0.f_9.clone();
t_687 = a0.f_11.clone();
t_688 = a0.f_12.clone();
t_689 = a0.f_13.clone();
t_690 = a0.f_14.clone();
t_691 = a0.f_15.clone();
t_692 = a0.f_16.clone();
t_693 = a0.f_17.clone();
t_694 = a0.f_18.clone();
t_695 = a0.f_19.clone();
t_696 = a0.f_20.clone();
t_697 = a0.f_21.clone();
t_698 = a0.f_22.clone();
t_699 = a0.f_23.clone();
t_700 = a0.f_24.clone();
t_701 = Tstrata_types_TenantSchema { f_0: t_677, f_1: t_678, f_2: t_679, f_3: t_680, f_4: t_681, f_5: t_682, f_6: t_683, f_7: t_684, f_8: t_685, f_9: t_686, f_10: x_644, f_11: t_687, f_12: t_688, f_13: t_689, f_14: t_690, f_15: t_691, f_16: t_692, f_17: t_693, f_18: t_694, f_19: t_695, f_20: t_696, f_21: t_697, f_22: t_698, f_23: t_699, f_24: t_700 };
r_702 = Tstd_Tuple2_19b4253f { f_0: t_676, f_1: t_701 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_702;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_703 = __f0.clone();
t_704 = a0.f_11.clone();
{ let __nm_s = t_704;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
t_705 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_706 = k_std_map_empty_6e5998d2();
t_707 = v_703.f_0.clone();
t_708 = k_std_map_insert_7e1520b1_u(t_705, t_706, t_707, v_703.clone());
r_713 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_708)) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_709 = __f0.clone();
t_710 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_711 = v_703.f_0.clone();
t_712 = k_std_map_insert_7e1520b1_u(t_710, v_709, t_711, v_703.clone());
r_713 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(t_712)) };
}
_ => {
__nm_trap();
}
}
}
x_714 = r_713;
t_715 = v_703.f_0.clone();
t_716 = t_715.f_0.clone();
t_717 = __nm_cat(&*(Arc::<str>::from("define automation ")), &*(t_716));
t_718 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_717)) };
t_719 = a0.f_0.clone();
t_720 = a0.f_1.clone();
t_721 = a0.f_2.clone();
t_722 = a0.f_3.clone();
t_723 = a0.f_4.clone();
t_724 = a0.f_5.clone();
t_725 = a0.f_6.clone();
t_726 = a0.f_7.clone();
t_727 = a0.f_8.clone();
t_728 = a0.f_9.clone();
t_729 = a0.f_10.clone();
t_730 = a0.f_12.clone();
t_731 = a0.f_13.clone();
t_732 = a0.f_14.clone();
t_733 = a0.f_15.clone();
t_734 = a0.f_16.clone();
t_735 = a0.f_17.clone();
t_736 = a0.f_18.clone();
t_737 = a0.f_19.clone();
t_738 = a0.f_20.clone();
t_739 = a0.f_21.clone();
t_740 = a0.f_22.clone();
t_741 = a0.f_23.clone();
t_742 = a0.f_24.clone();
t_743 = Tstrata_types_TenantSchema { f_0: t_719, f_1: t_720, f_2: t_721, f_3: t_722, f_4: t_723, f_5: t_724, f_6: t_725, f_7: t_726, f_8: t_727, f_9: t_728, f_10: t_729, f_11: x_714, f_12: t_730, f_13: t_731, f_14: t_732, f_15: t_733, f_16: t_734, f_17: t_735, f_18: t_736, f_19: t_737, f_20: t_738, f_21: t_739, f_22: t_740, f_23: t_741, f_24: t_742 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_718, f_1: t_743 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_744 = __f0.clone();
t_745 = a0.f_11.clone();
{ let __nm_s = t_745;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_748 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_746 = __f0.clone();
t_747 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_748 = k_std_map_has_c4ce051a_u(t_747, v_746, v_744.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_748) != 0 {
t_749 = a0.f_10.clone();
{ let __nm_s = t_749;
match &*__nm_s.v {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_751 = Arc::new(Vec::<Tstrata_types_TriggerDef>::new());
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
v_750 = __f0.clone();
r_751 = k_std_map_values_bef05adb(v_750);
}
_ => {
__nm_trap();
}
}
}
t_752 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) };
t_753 = t_752;
t_755 = 0u64;
t_756 = (r_751.len() as u64);
'l_L_757: loop {
__nm_tick("strata.kernel.transition.apply_change");
if ((((t_755) >= (t_756)) as u8)) != 0 {
break 'l_L_757;
} else {
}
t_754 = r_751[__nm_ix(t_755)].clone();
{ let __nm_s = t_753.clone();
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
t_758 = t_754.f_3.clone();
t_759 = k_strata_types_WorkflowId_eq_48098d37_u(t_758, v_744.clone());
if (t_759) != 0 {
r_760 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C1(t_754)) };
} else {
r_760 = Tstd_Option_39bada3f { v: Arc::new(__nm_Tstd_Option_39bada3f::C0) };
}
r_762 = r_760;
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_761 = __f0.clone();
r_762 = t_753;
}
_ => {
__nm_trap();
}
}
}
t_753 = r_762;
t_755 = (t_755).wrapping_add(1u64);
}
x_763 = t_753;
{ let __nm_s = x_763;
match &*__nm_s.v {
__nm_Tstd_Option_39bada3f::C0 => {
t_764 = a0.f_11.clone();
{ let __nm_s = t_764;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_767 = Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_765 = __f0.clone();
t_766 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_767 = k_std_map_get_6bbdd595_u(t_766, v_765, v_744.clone());
}
_ => {
__nm_trap();
}
}
}
x_768 = r_767;
t_769 = a0.f_11.clone();
{ let __nm_s = t_769;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_777 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_770 = __f0.clone();
t_771 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
x_772 = k_std_map_remove_5366be11_u(t_771, v_770, v_744.clone());
t_773 = k_std_map_size_af0dfc35(x_772.clone());
t_774 = Big::S(0i64);
t_775 = __nm_beq(t_773, t_774);
if (t_775) != 0 {
r_776 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) };
} else {
r_776 = Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C1(x_772)) };
}
r_777 = r_776;
}
_ => {
__nm_trap();
}
}
}
x_778 = r_777;
t_779 = v_744.f_0.clone();
t_780 = __nm_cat(&*(Arc::<str>::from("remove automation ")), &*(t_779));
t_781 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_780)) };
t_782 = a0.f_0.clone();
t_783 = a0.f_1.clone();
t_784 = a0.f_2.clone();
t_785 = a0.f_3.clone();
t_786 = a0.f_4.clone();
t_787 = a0.f_5.clone();
t_788 = a0.f_6.clone();
t_789 = a0.f_7.clone();
t_790 = a0.f_8.clone();
t_791 = a0.f_9.clone();
t_792 = a0.f_10.clone();
t_793 = a0.f_12.clone();
t_794 = a0.f_13.clone();
t_795 = a0.f_14.clone();
t_796 = a0.f_15.clone();
t_797 = a0.f_16.clone();
t_798 = a0.f_17.clone();
t_799 = a0.f_18.clone();
t_800 = a0.f_19.clone();
t_801 = a0.f_20.clone();
t_802 = a0.f_21.clone();
t_803 = a0.f_22.clone();
t_804 = a0.f_23.clone();
t_805 = a0.f_24.clone();
t_806 = Tstrata_types_TenantSchema { f_0: t_782, f_1: t_783, f_2: t_784, f_3: t_785, f_4: t_786, f_5: t_787, f_6: t_788, f_7: t_789, f_8: t_790, f_9: t_791, f_10: t_792, f_11: x_778, f_12: t_793, f_13: t_794, f_14: t_795, f_15: t_796, f_16: t_797, f_17: t_798, f_18: t_799, f_19: t_800, f_20: t_801, f_21: t_802, f_22: t_803, f_23: t_804, f_24: t_805 };
r_815 = Tstd_Tuple2_19b4253f { f_0: t_781, f_1: t_806 };
}
__nm_Tstd_Option_39bada3f::C1(__f0) => {
v_807 = __f0.clone();
t_808 = v_744.f_0.clone();
t_809 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_808));
t_810 = __nm_cat(&*(t_809), &*(Arc::<str>::from(" is named by trigger ")));
t_811 = v_807.f_0.clone();
t_812 = t_811.f_0.clone();
t_813 = __nm_cat(&*(t_810), &*(t_812));
t_814 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_813)) };
r_815 = Tstd_Tuple2_19b4253f { f_0: t_814, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_819 = r_815;
} else {
t_816 = v_744.f_0.clone();
t_817 = __nm_cat(&*(Arc::<str>::from("no automation ")), &*(t_816));
t_818 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_817)) };
r_819 = Tstd_Tuple2_19b4253f { f_0: t_818, f_1: a0 };
}
r_1626 = r_819;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_820 = __f0.clone();
t_821 = a0.f_12.clone();
{ let __nm_s = t_821;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
t_822 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_823 = k_std_map_empty_40674507();
t_824 = v_820.f_0.clone();
t_825 = k_std_map_insert_80c0a0e4_u(t_822, t_823, t_824, v_820.clone());
r_830 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(t_825)) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_826 = __f0.clone();
t_827 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_828 = v_820.f_0.clone();
t_829 = k_std_map_insert_80c0a0e4_u(t_827, v_826, t_828, v_820.clone());
r_830 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(t_829)) };
}
_ => {
__nm_trap();
}
}
}
x_831 = r_830;
t_832 = v_820.f_0.clone();
t_833 = t_832.f_0.clone();
t_834 = __nm_cat(&*(Arc::<str>::from("define operation ")), &*(t_833));
t_835 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_834)) };
t_836 = a0.f_0.clone();
t_837 = a0.f_1.clone();
t_838 = a0.f_2.clone();
t_839 = a0.f_3.clone();
t_840 = a0.f_4.clone();
t_841 = a0.f_5.clone();
t_842 = a0.f_6.clone();
t_843 = a0.f_7.clone();
t_844 = a0.f_8.clone();
t_845 = a0.f_9.clone();
t_846 = a0.f_10.clone();
t_847 = a0.f_11.clone();
t_848 = a0.f_13.clone();
t_849 = a0.f_14.clone();
t_850 = a0.f_15.clone();
t_851 = a0.f_16.clone();
t_852 = a0.f_17.clone();
t_853 = a0.f_18.clone();
t_854 = a0.f_19.clone();
t_855 = a0.f_20.clone();
t_856 = a0.f_21.clone();
t_857 = a0.f_22.clone();
t_858 = a0.f_23.clone();
t_859 = a0.f_24.clone();
t_860 = Tstrata_types_TenantSchema { f_0: t_836, f_1: t_837, f_2: t_838, f_3: t_839, f_4: t_840, f_5: t_841, f_6: t_842, f_7: t_843, f_8: t_844, f_9: t_845, f_10: t_846, f_11: t_847, f_12: x_831, f_13: t_848, f_14: t_849, f_15: t_850, f_16: t_851, f_17: t_852, f_18: t_853, f_19: t_854, f_20: t_855, f_21: t_856, f_22: t_857, f_23: t_858, f_24: t_859 };
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_835, f_1: t_860 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_861 = __f0.clone();
t_862 = a0.f_12.clone();
{ let __nm_s = t_862;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_865 = Tstd_Option_113152d7 { v: Arc::new(__nm_Tstd_Option_113152d7::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_863 = __f0.clone();
t_864 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
r_865 = k_std_map_get_086d788b_u(t_864, v_863, v_861.clone());
}
_ => {
__nm_trap();
}
}
}
x_866 = r_865;
t_867 = a0.f_12.clone();
{ let __nm_s = t_867;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_875 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) };
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_868 = __f0.clone();
t_869 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
x_870 = k_std_map_remove_d0bd5da1_u(t_869, v_868, v_861.clone());
t_871 = k_std_map_size_cb0e5958(x_870.clone());
t_872 = Big::S(0i64);
t_873 = __nm_beq(t_871, t_872);
if (t_873) != 0 {
r_874 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) };
} else {
r_874 = Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C1(x_870)) };
}
r_875 = r_874;
}
_ => {
__nm_trap();
}
}
}
x_876 = r_875;
{ let __nm_s = x_866;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
t_877 = v_861.f_0.clone();
t_878 = __nm_cat(&*(Arc::<str>::from("no operation ")), &*(t_877));
t_879 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_878)) };
t_880 = a0.f_0.clone();
t_881 = a0.f_1.clone();
t_882 = a0.f_2.clone();
t_883 = a0.f_3.clone();
t_884 = a0.f_4.clone();
t_885 = a0.f_5.clone();
t_886 = a0.f_6.clone();
t_887 = a0.f_7.clone();
t_888 = a0.f_8.clone();
t_889 = a0.f_9.clone();
t_890 = a0.f_10.clone();
t_891 = a0.f_11.clone();
t_892 = a0.f_13.clone();
t_893 = a0.f_14.clone();
t_894 = a0.f_15.clone();
t_895 = a0.f_16.clone();
t_896 = a0.f_17.clone();
t_897 = a0.f_18.clone();
t_898 = a0.f_19.clone();
t_899 = a0.f_20.clone();
t_900 = a0.f_21.clone();
t_901 = a0.f_22.clone();
t_902 = a0.f_23.clone();
t_903 = a0.f_24.clone();
t_904 = Tstrata_types_TenantSchema { f_0: t_880, f_1: t_881, f_2: t_882, f_3: t_883, f_4: t_884, f_5: t_885, f_6: t_886, f_7: t_887, f_8: t_888, f_9: t_889, f_10: t_890, f_11: t_891, f_12: x_876, f_13: t_892, f_14: t_893, f_15: t_894, f_16: t_895, f_17: t_896, f_18: t_897, f_19: t_898, f_20: t_899, f_21: t_900, f_22: t_901, f_23: t_902, f_24: t_903 };
r_934 = Tstd_Tuple2_19b4253f { f_0: t_879, f_1: t_904 };
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_905 = __f0.clone();
t_906 = v_861.f_0.clone();
t_907 = __nm_cat(&*(Arc::<str>::from("remove operation ")), &*(t_906));
t_908 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_907)) };
t_909 = a0.f_0.clone();
t_910 = a0.f_1.clone();
t_911 = a0.f_2.clone();
t_912 = a0.f_3.clone();
t_913 = a0.f_4.clone();
t_914 = a0.f_5.clone();
t_915 = a0.f_6.clone();
t_916 = a0.f_7.clone();
t_917 = a0.f_8.clone();
t_918 = a0.f_9.clone();
t_919 = a0.f_10.clone();
t_920 = a0.f_11.clone();
t_921 = a0.f_13.clone();
t_922 = a0.f_14.clone();
t_923 = a0.f_15.clone();
t_924 = a0.f_16.clone();
t_925 = a0.f_17.clone();
t_926 = a0.f_18.clone();
t_927 = a0.f_19.clone();
t_928 = a0.f_20.clone();
t_929 = a0.f_21.clone();
t_930 = a0.f_22.clone();
t_931 = a0.f_23.clone();
t_932 = a0.f_24.clone();
t_933 = Tstrata_types_TenantSchema { f_0: t_909, f_1: t_910, f_2: t_911, f_3: t_912, f_4: t_913, f_5: t_914, f_6: t_915, f_7: t_916, f_8: t_917, f_9: t_918, f_10: t_919, f_11: t_920, f_12: x_876, f_13: t_921, f_14: t_922, f_15: t_923, f_16: t_924, f_17: t_925, f_18: t_926, f_19: t_927, f_20: t_928, f_21: t_929, f_22: t_930, f_23: t_931, f_24: t_932 };
r_934 = Tstd_Tuple2_19b4253f { f_0: t_908, f_1: t_933 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_934;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_935 = __f0.clone();
v_936 = __f1.clone();
t_937 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_935.clone());
{ let __nm_s = t_937;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_938 = __f0.clone();
t_939 = v_938.f_8.clone();
{ let __nm_s = t_939;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
t_940 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_941 = k_std_map_empty_74140bed();
t_942 = v_936.f_0.clone();
t_943 = k_std_map_insert_15326956_u(t_940, t_941, t_942, v_936.clone());
r_948 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(t_943)) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_944 = __f0.clone();
t_945 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
t_946 = v_936.f_0.clone();
t_947 = k_std_map_insert_15326956_u(t_945, v_944, t_946, v_936.clone());
r_948 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(t_947)) };
}
_ => {
__nm_trap();
}
}
}
x_949 = r_948;
t_950 = v_938.f_0.clone();
t_951 = v_938.f_1.clone();
t_952 = v_938.f_2.clone();
t_953 = v_938.f_3.clone();
t_954 = v_938.f_4.clone();
t_955 = v_938.f_5.clone();
t_956 = v_938.f_6.clone();
t_957 = v_938.f_7.clone();
t_958 = v_938.f_9.clone();
t_959 = v_938.f_10.clone();
x_960 = Tstrata_types_ObjectTypeDef { f_0: t_950, f_1: t_951, f_2: t_952, f_3: t_953, f_4: t_954, f_5: t_955, f_6: t_956, f_7: t_957, f_8: x_949, f_9: t_958, f_10: t_959 };
x_961 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_935.clone(), x_960);
t_962 = v_935.f_0.clone();
t_963 = __nm_cat(&*(Arc::<str>::from("define unique constraint ")), &*(t_962));
t_964 = __nm_cat(&*(t_963), &*(Arc::<str>::from(".")));
t_965 = v_936.f_0.clone();
t_966 = t_965.f_0.clone();
t_967 = __nm_cat(&*(t_964), &*(t_966));
t_968 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_967)) };
r_971 = Tstd_Tuple2_19b4253f { f_0: t_968, f_1: x_961 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_969 = __f0.clone();
t_970 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_969)) };
r_971 = Tstd_Tuple2_19b4253f { f_0: t_970, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_971;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_972 = __f0.clone();
v_973 = __f1.clone();
t_974 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_972.clone());
{ let __nm_s = t_974;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_975 = __f0.clone();
t_976 = v_975.f_8.clone();
{ let __nm_s = t_976;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_979 = Tstd_Option_6ec737ea { v: Arc::new(__nm_Tstd_Option_6ec737ea::C0) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_977 = __f0.clone();
t_978 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
r_979 = k_std_map_get_ef65bc55_u(t_978, v_977, v_973.clone());
}
_ => {
__nm_trap();
}
}
}
x_980 = r_979;
t_981 = v_975.f_8.clone();
{ let __nm_s = t_981;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_989 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_982 = __f0.clone();
t_983 = { (Arc::new(move |_a0: Tstrata_types_ConstraintId| -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering> { k_strata_types_ConstraintId_cmp_19766963(_a0) }) as Arc<dyn Fn(Tstrata_types_ConstraintId) -> Arc<dyn Fn(Tstrata_types_ConstraintId) -> Tstd_Ordering>>) };
x_984 = k_std_map_remove_2919062d_u(t_983, v_982, v_973.clone());
t_985 = k_std_map_size_bda0d391(x_984.clone());
t_986 = Big::S(0i64);
t_987 = __nm_beq(t_985, t_986);
if (t_987) != 0 {
r_988 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C0) };
} else {
r_988 = Tstd_Option_c9be13ba { v: Arc::new(__nm_Tstd_Option_c9be13ba::C1(x_984)) };
}
r_989 = r_988;
}
_ => {
__nm_trap();
}
}
}
x_990 = r_989;
t_991 = v_975.f_0.clone();
t_992 = v_975.f_1.clone();
t_993 = v_975.f_2.clone();
t_994 = v_975.f_3.clone();
t_995 = v_975.f_4.clone();
t_996 = v_975.f_5.clone();
t_997 = v_975.f_6.clone();
t_998 = v_975.f_7.clone();
t_999 = v_975.f_9.clone();
t_1000 = v_975.f_10.clone();
x_1001 = Tstrata_types_ObjectTypeDef { f_0: t_991, f_1: t_992, f_2: t_993, f_3: t_994, f_4: t_995, f_5: t_996, f_6: t_997, f_7: t_998, f_8: x_990, f_9: t_999, f_10: t_1000 };
x_1002 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_972.clone(), x_1001);
{ let __nm_s = x_980;
match &*__nm_s.v {
__nm_Tstd_Option_6ec737ea::C0 => {
t_1003 = v_972.f_0.clone();
t_1004 = __nm_cat(&*(Arc::<str>::from("no unique constraint ")), &*(t_1003));
t_1005 = __nm_cat(&*(t_1004), &*(Arc::<str>::from(".")));
t_1006 = v_973.f_0.clone();
t_1007 = __nm_cat(&*(t_1005), &*(t_1006));
t_1008 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1007)) };
r_1016 = Tstd_Tuple2_19b4253f { f_0: t_1008, f_1: x_1002 };
}
__nm_Tstd_Option_6ec737ea::C1(__f0) => {
v_1009 = __f0.clone();
t_1010 = v_972.f_0.clone();
t_1011 = __nm_cat(&*(Arc::<str>::from("remove unique constraint ")), &*(t_1010));
t_1012 = __nm_cat(&*(t_1011), &*(Arc::<str>::from(".")));
t_1013 = v_973.f_0.clone();
t_1014 = __nm_cat(&*(t_1012), &*(t_1013));
t_1015 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1014)) };
r_1016 = Tstd_Tuple2_19b4253f { f_0: t_1015, f_1: x_1002 };
}
_ => {
__nm_trap();
}
}
}
r_1019 = r_1016;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1017 = __f0.clone();
t_1018 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1017)) };
r_1019 = Tstd_Tuple2_19b4253f { f_0: t_1018, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1019;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_1020 = __f0.clone();
t_1021 = k_strata_kernel_settings_apply_define_dee309ea_u(a0, v_1020);
t_1022 = t_1021.f_0.clone();
t_1023 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1022)) };
t_1024 = t_1021.f_1.clone();
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_1023, f_1: t_1024 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_1025 = __f0.clone();
t_1026 = k_strata_kernel_settings_apply_remove_481ecef8_u(a0, v_1025);
t_1027 = t_1026.f_0.clone();
{ let __nm_s = t_1027;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1028 = __f0.clone();
t_1029 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1028)) };
t_1030 = t_1026.f_1.clone();
r_1034 = Tstd_Tuple2_19b4253f { f_0: t_1029, f_1: t_1030 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1031 = __f0.clone();
t_1032 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1031)) };
t_1033 = t_1026.f_1.clone();
r_1034 = Tstd_Tuple2_19b4253f { f_0: t_1032, f_1: t_1033 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1034;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_1035 = __f0.clone();
t_1036 = k_strata_kernel_capabilities_apply_define_3e7651a4_u(a0, v_1035);
t_1037 = t_1036.f_0.clone();
t_1038 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1037)) };
t_1039 = t_1036.f_1.clone();
r_1626 = Tstd_Tuple2_19b4253f { f_0: t_1038, f_1: t_1039 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_1040 = __f0.clone();
t_1041 = k_strata_kernel_capabilities_apply_remove_3d6bf36a_u(a0, v_1040);
t_1042 = t_1041.f_0.clone();
{ let __nm_s = t_1042;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1043 = __f0.clone();
t_1044 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1043)) };
t_1045 = t_1041.f_1.clone();
r_1049 = Tstd_Tuple2_19b4253f { f_0: t_1044, f_1: t_1045 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1046 = __f0.clone();
t_1047 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1046)) };
t_1048 = t_1041.f_1.clone();
r_1049 = Tstd_Tuple2_19b4253f { f_0: t_1047, f_1: t_1048 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1049;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_1050 = __f0.clone();
t_1051 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C28(v_1050)) };
t_1052 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_1051);
t_1053 = t_1052.f_0.clone();
{ let __nm_s = t_1053;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1054 = __f0.clone();
t_1055 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1054)) };
t_1056 = t_1052.f_1.clone();
r_1060 = Tstd_Tuple2_19b4253f { f_0: t_1055, f_1: t_1056 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1057 = __f0.clone();
t_1058 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1057)) };
t_1059 = t_1052.f_1.clone();
r_1060 = Tstd_Tuple2_19b4253f { f_0: t_1058, f_1: t_1059 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1060;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_1061 = __f0.clone();
t_1062 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C29(v_1061)) };
t_1063 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_1062);
t_1064 = t_1063.f_0.clone();
{ let __nm_s = t_1064;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1065 = __f0.clone();
t_1066 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1065)) };
t_1067 = t_1063.f_1.clone();
r_1071 = Tstd_Tuple2_19b4253f { f_0: t_1066, f_1: t_1067 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1068 = __f0.clone();
t_1069 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1068)) };
t_1070 = t_1063.f_1.clone();
r_1071 = Tstd_Tuple2_19b4253f { f_0: t_1069, f_1: t_1070 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1071;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_1072 = __f0.clone();
t_1073 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C30(v_1072)) };
t_1074 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_1073);
t_1075 = t_1074.f_0.clone();
{ let __nm_s = t_1075;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1076 = __f0.clone();
t_1077 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1076)) };
t_1078 = t_1074.f_1.clone();
r_1082 = Tstd_Tuple2_19b4253f { f_0: t_1077, f_1: t_1078 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1079 = __f0.clone();
t_1080 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1079)) };
t_1081 = t_1074.f_1.clone();
r_1082 = Tstd_Tuple2_19b4253f { f_0: t_1080, f_1: t_1081 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1082;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_1083 = __f0.clone();
t_1084 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C31(v_1083)) };
t_1085 = k_strata_kernel_ledger_apply_change_83412a87_u(a0, t_1084);
t_1086 = t_1085.f_0.clone();
{ let __nm_s = t_1086;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1087 = __f0.clone();
t_1088 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1087)) };
t_1089 = t_1085.f_1.clone();
r_1093 = Tstd_Tuple2_19b4253f { f_0: t_1088, f_1: t_1089 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1090 = __f0.clone();
t_1091 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1090)) };
t_1092 = t_1085.f_1.clone();
r_1093 = Tstd_Tuple2_19b4253f { f_0: t_1091, f_1: t_1092 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1093;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_1094 = __f0.clone();
v_1095 = __f1.clone();
t_1096 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C32(v_1094, v_1095)) };
t_1097 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1096);
t_1098 = t_1097.f_0.clone();
{ let __nm_s = t_1098;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1099 = __f0.clone();
t_1100 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1099)) };
t_1101 = t_1097.f_1.clone();
r_1105 = Tstd_Tuple2_19b4253f { f_0: t_1100, f_1: t_1101 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1102 = __f0.clone();
t_1103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1102)) };
t_1104 = t_1097.f_1.clone();
r_1105 = Tstd_Tuple2_19b4253f { f_0: t_1103, f_1: t_1104 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1105;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_1106 = __f0.clone();
t_1107 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C33(v_1106)) };
t_1108 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1107);
t_1109 = t_1108.f_0.clone();
{ let __nm_s = t_1109;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1110 = __f0.clone();
t_1111 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1110)) };
t_1112 = t_1108.f_1.clone();
r_1116 = Tstd_Tuple2_19b4253f { f_0: t_1111, f_1: t_1112 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1113 = __f0.clone();
t_1114 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1113)) };
t_1115 = t_1108.f_1.clone();
r_1116 = Tstd_Tuple2_19b4253f { f_0: t_1114, f_1: t_1115 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1116;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_1117 = __f0.clone();
v_1118 = __f1.clone();
t_1119 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C34(v_1117, v_1118)) };
t_1120 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1119);
t_1121 = t_1120.f_0.clone();
{ let __nm_s = t_1121;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1122 = __f0.clone();
t_1123 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1122)) };
t_1124 = t_1120.f_1.clone();
r_1128 = Tstd_Tuple2_19b4253f { f_0: t_1123, f_1: t_1124 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1125 = __f0.clone();
t_1126 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1125)) };
t_1127 = t_1120.f_1.clone();
r_1128 = Tstd_Tuple2_19b4253f { f_0: t_1126, f_1: t_1127 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1128;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_1129 = __f0.clone();
t_1130 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C35(v_1129)) };
t_1131 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1130);
t_1132 = t_1131.f_0.clone();
{ let __nm_s = t_1132;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1133 = __f0.clone();
t_1134 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1133)) };
t_1135 = t_1131.f_1.clone();
r_1139 = Tstd_Tuple2_19b4253f { f_0: t_1134, f_1: t_1135 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1136 = __f0.clone();
t_1137 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1136)) };
t_1138 = t_1131.f_1.clone();
r_1139 = Tstd_Tuple2_19b4253f { f_0: t_1137, f_1: t_1138 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1139;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_1140 = __f0.clone();
v_1141 = __f1.clone();
t_1142 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C36(v_1140, v_1141)) };
t_1143 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1142);
t_1144 = t_1143.f_0.clone();
{ let __nm_s = t_1144;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1145 = __f0.clone();
t_1146 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1145)) };
t_1147 = t_1143.f_1.clone();
r_1151 = Tstd_Tuple2_19b4253f { f_0: t_1146, f_1: t_1147 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1148 = __f0.clone();
t_1149 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1148)) };
t_1150 = t_1143.f_1.clone();
r_1151 = Tstd_Tuple2_19b4253f { f_0: t_1149, f_1: t_1150 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1151;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_1152 = __f0.clone();
t_1153 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C37(v_1152)) };
t_1154 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1153);
t_1155 = t_1154.f_0.clone();
{ let __nm_s = t_1155;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1156 = __f0.clone();
t_1157 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1156)) };
t_1158 = t_1154.f_1.clone();
r_1162 = Tstd_Tuple2_19b4253f { f_0: t_1157, f_1: t_1158 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1159 = __f0.clone();
t_1160 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1159)) };
t_1161 = t_1154.f_1.clone();
r_1162 = Tstd_Tuple2_19b4253f { f_0: t_1160, f_1: t_1161 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1162;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_1163 = __f0.clone();
v_1164 = __f1.clone();
t_1165 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C38(v_1163, v_1164)) };
t_1166 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1165);
t_1167 = t_1166.f_0.clone();
{ let __nm_s = t_1167;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1168 = __f0.clone();
t_1169 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1168)) };
t_1170 = t_1166.f_1.clone();
r_1174 = Tstd_Tuple2_19b4253f { f_0: t_1169, f_1: t_1170 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1171 = __f0.clone();
t_1172 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1171)) };
t_1173 = t_1166.f_1.clone();
r_1174 = Tstd_Tuple2_19b4253f { f_0: t_1172, f_1: t_1173 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1174;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_1175 = __f0.clone();
t_1176 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C39(v_1175)) };
t_1177 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1176);
t_1178 = t_1177.f_0.clone();
{ let __nm_s = t_1178;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1179 = __f0.clone();
t_1180 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1179)) };
t_1181 = t_1177.f_1.clone();
r_1185 = Tstd_Tuple2_19b4253f { f_0: t_1180, f_1: t_1181 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1182 = __f0.clone();
t_1183 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1182)) };
t_1184 = t_1177.f_1.clone();
r_1185 = Tstd_Tuple2_19b4253f { f_0: t_1183, f_1: t_1184 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1185;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_1186 = __f0.clone();
v_1187 = __f1.clone();
t_1188 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C40(v_1186, v_1187)) };
t_1189 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1188);
t_1190 = t_1189.f_0.clone();
{ let __nm_s = t_1190;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1191 = __f0.clone();
t_1192 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1191)) };
t_1193 = t_1189.f_1.clone();
r_1197 = Tstd_Tuple2_19b4253f { f_0: t_1192, f_1: t_1193 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1194 = __f0.clone();
t_1195 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1194)) };
t_1196 = t_1189.f_1.clone();
r_1197 = Tstd_Tuple2_19b4253f { f_0: t_1195, f_1: t_1196 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1197;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_1198 = __f0.clone();
t_1199 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C41(v_1198)) };
t_1200 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1199);
t_1201 = t_1200.f_0.clone();
{ let __nm_s = t_1201;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1202 = __f0.clone();
t_1203 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1202)) };
t_1204 = t_1200.f_1.clone();
r_1208 = Tstd_Tuple2_19b4253f { f_0: t_1203, f_1: t_1204 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1205 = __f0.clone();
t_1206 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1205)) };
t_1207 = t_1200.f_1.clone();
r_1208 = Tstd_Tuple2_19b4253f { f_0: t_1206, f_1: t_1207 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1208;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_1209 = __f0.clone();
t_1210 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C42(v_1209)) };
t_1211 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1210);
t_1212 = t_1211.f_0.clone();
{ let __nm_s = t_1212;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1213 = __f0.clone();
t_1214 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1213)) };
t_1215 = t_1211.f_1.clone();
r_1219 = Tstd_Tuple2_19b4253f { f_0: t_1214, f_1: t_1215 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1216 = __f0.clone();
t_1217 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1216)) };
t_1218 = t_1211.f_1.clone();
r_1219 = Tstd_Tuple2_19b4253f { f_0: t_1217, f_1: t_1218 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1219;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_1220 = __f0.clone();
t_1221 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C43(v_1220)) };
t_1222 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1221);
t_1223 = t_1222.f_0.clone();
{ let __nm_s = t_1223;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1224 = __f0.clone();
t_1225 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1224)) };
t_1226 = t_1222.f_1.clone();
r_1230 = Tstd_Tuple2_19b4253f { f_0: t_1225, f_1: t_1226 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1227 = __f0.clone();
t_1228 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1227)) };
t_1229 = t_1222.f_1.clone();
r_1230 = Tstd_Tuple2_19b4253f { f_0: t_1228, f_1: t_1229 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1230;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_1231 = __f0.clone();
t_1232 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C44(v_1231)) };
t_1233 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1232);
t_1234 = t_1233.f_0.clone();
{ let __nm_s = t_1234;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1235 = __f0.clone();
t_1236 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1235)) };
t_1237 = t_1233.f_1.clone();
r_1241 = Tstd_Tuple2_19b4253f { f_0: t_1236, f_1: t_1237 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1238 = __f0.clone();
t_1239 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1238)) };
t_1240 = t_1233.f_1.clone();
r_1241 = Tstd_Tuple2_19b4253f { f_0: t_1239, f_1: t_1240 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1241;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_1242 = __f0.clone();
t_1243 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C45(v_1242)) };
t_1244 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1243);
t_1245 = t_1244.f_0.clone();
{ let __nm_s = t_1245;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1246 = __f0.clone();
t_1247 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1246)) };
t_1248 = t_1244.f_1.clone();
r_1252 = Tstd_Tuple2_19b4253f { f_0: t_1247, f_1: t_1248 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1249 = __f0.clone();
t_1250 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1249)) };
t_1251 = t_1244.f_1.clone();
r_1252 = Tstd_Tuple2_19b4253f { f_0: t_1250, f_1: t_1251 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1252;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_1253 = __f0.clone();
t_1254 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C46(v_1253)) };
t_1255 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1254);
t_1256 = t_1255.f_0.clone();
{ let __nm_s = t_1256;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1257 = __f0.clone();
t_1258 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1257)) };
t_1259 = t_1255.f_1.clone();
r_1263 = Tstd_Tuple2_19b4253f { f_0: t_1258, f_1: t_1259 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1260 = __f0.clone();
t_1261 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1260)) };
t_1262 = t_1255.f_1.clone();
r_1263 = Tstd_Tuple2_19b4253f { f_0: t_1261, f_1: t_1262 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1263;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_1264 = __f0.clone();
t_1265 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C47(v_1264)) };
t_1266 = k_strata_kernel_templates_apply_4ca7377d_u(a0, t_1265);
t_1267 = t_1266.f_0.clone();
{ let __nm_s = t_1267;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1268 = __f0.clone();
t_1269 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1268)) };
t_1270 = t_1266.f_1.clone();
r_1274 = Tstd_Tuple2_19b4253f { f_0: t_1269, f_1: t_1270 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1271 = __f0.clone();
t_1272 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1271)) };
t_1273 = t_1266.f_1.clone();
r_1274 = Tstd_Tuple2_19b4253f { f_0: t_1272, f_1: t_1273 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1274;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_1275 = __f0.clone();
t_1276 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C48(v_1275)) };
t_1277 = k_strata_kernel_products_apply_ae07703d_u(a0, t_1276);
t_1278 = t_1277.f_0.clone();
{ let __nm_s = t_1278;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1279 = __f0.clone();
t_1280 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1279)) };
t_1281 = t_1277.f_1.clone();
r_1285 = Tstd_Tuple2_19b4253f { f_0: t_1280, f_1: t_1281 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1282 = __f0.clone();
t_1283 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1282)) };
t_1284 = t_1277.f_1.clone();
r_1285 = Tstd_Tuple2_19b4253f { f_0: t_1283, f_1: t_1284 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1285;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_1286 = __f0.clone();
t_1287 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C49(v_1286)) };
t_1288 = k_strata_kernel_products_apply_ae07703d_u(a0, t_1287);
t_1289 = t_1288.f_0.clone();
{ let __nm_s = t_1289;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1290 = __f0.clone();
t_1291 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1290)) };
t_1292 = t_1288.f_1.clone();
r_1296 = Tstd_Tuple2_19b4253f { f_0: t_1291, f_1: t_1292 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1293 = __f0.clone();
t_1294 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1293)) };
t_1295 = t_1288.f_1.clone();
r_1296 = Tstd_Tuple2_19b4253f { f_0: t_1294, f_1: t_1295 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1296;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_1297 = __f0.clone();
v_1298 = __f1.clone();
t_1299 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C50(v_1297, v_1298)) };
t_1300 = k_strata_kernel_search_apply_95751212_u(a0, t_1299);
t_1301 = t_1300.f_0.clone();
{ let __nm_s = t_1301;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1302 = __f0.clone();
t_1303 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1302)) };
t_1304 = t_1300.f_1.clone();
r_1308 = Tstd_Tuple2_19b4253f { f_0: t_1303, f_1: t_1304 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1305 = __f0.clone();
t_1306 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1305)) };
t_1307 = t_1300.f_1.clone();
r_1308 = Tstd_Tuple2_19b4253f { f_0: t_1306, f_1: t_1307 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1308;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_1309 = __f0.clone();
t_1310 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C51(v_1309)) };
t_1311 = k_strata_kernel_search_apply_95751212_u(a0, t_1310);
t_1312 = t_1311.f_0.clone();
{ let __nm_s = t_1312;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1313 = __f0.clone();
t_1314 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1313)) };
t_1315 = t_1311.f_1.clone();
r_1319 = Tstd_Tuple2_19b4253f { f_0: t_1314, f_1: t_1315 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1316 = __f0.clone();
t_1317 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1316)) };
t_1318 = t_1311.f_1.clone();
r_1319 = Tstd_Tuple2_19b4253f { f_0: t_1317, f_1: t_1318 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1319;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_1320 = __f0.clone();
t_1321 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C52(v_1320)) };
t_1322 = k_strata_kernel_object_meta_apply_d9188353_u(a0, t_1321);
t_1323 = t_1322.f_0.clone();
{ let __nm_s = t_1323;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1324 = __f0.clone();
t_1325 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1324)) };
t_1326 = t_1322.f_1.clone();
r_1330 = Tstd_Tuple2_19b4253f { f_0: t_1325, f_1: t_1326 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1327 = __f0.clone();
t_1328 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1327)) };
t_1329 = t_1322.f_1.clone();
r_1330 = Tstd_Tuple2_19b4253f { f_0: t_1328, f_1: t_1329 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1330;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_1331 = __f0.clone();
v_1332 = __f1.clone();
v_1333 = __f2.clone();
t_1334 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C53(v_1331.clone(), v_1332.clone(), v_1333.clone())) };
t_1335 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(t_1334, a0);
t_1336 = t_1335.f_0.clone();
{ let __nm_s = t_1336;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_1337 = __f0.clone();
t_1338 = t_1335.f_1.clone();
t_1339 = k_strata_kernel_object_meta_object_e137fa90_u(t_1338, v_1331.clone());
{ let __nm_s = t_1339;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_1340 = __f0.clone();
t_1341 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1342 = v_1340.f_2.clone();
t_1343 = k_std_map_get_57f6cd71_u(t_1341, t_1342, v_1332.clone());
{ let __nm_s = t_1343;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_1344 = v_1331.f_0.clone();
t_1345 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_1344));
t_1346 = __nm_cat(&*(t_1345), &*(Arc::<str>::from(".")));
t_1347 = v_1332.f_0.clone();
t_1348 = __nm_cat(&*(t_1346), &*(t_1347));
t_1349 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1348)) };
t_1350 = t_1335.f_1.clone();
r_1389 = Tstd_Tuple2_19b4253f { f_0: t_1349, f_1: t_1350 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1351 = __f0.clone();
t_1352 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1353 = v_1340.f_2.clone();
x_1354 = k_std_map_remove_d05eee02_u(t_1352, t_1353, v_1332.clone());
t_1355 = v_1351.f_1.clone();
t_1356 = v_1351.f_2.clone();
t_1357 = v_1351.f_3.clone();
t_1358 = v_1351.f_4.clone();
t_1359 = v_1351.f_5.clone();
t_1360 = v_1351.f_6.clone();
t_1361 = v_1351.f_7.clone();
t_1362 = v_1351.f_8.clone();
t_1363 = v_1351.f_9.clone();
x_1364 = Tstrata_types_FieldDef { f_0: v_1333.clone(), f_1: t_1355, f_2: t_1356, f_3: t_1357, f_4: t_1358, f_5: t_1359, f_6: t_1360, f_7: t_1361, f_8: t_1362, f_9: t_1363 };
t_1365 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_1366 = k_std_map_insert_26864234_u(t_1365, x_1354, v_1333.clone(), x_1364);
t_1367 = v_1340.f_0.clone();
t_1368 = v_1340.f_1.clone();
t_1369 = v_1340.f_3.clone();
t_1370 = v_1340.f_4.clone();
t_1371 = v_1340.f_5.clone();
t_1372 = v_1340.f_6.clone();
t_1373 = v_1340.f_7.clone();
t_1374 = v_1340.f_8.clone();
t_1375 = v_1340.f_9.clone();
t_1376 = v_1340.f_10.clone();
x_1377 = Tstrata_types_ObjectTypeDef { f_0: t_1367, f_1: t_1368, f_2: x_1366, f_3: t_1369, f_4: t_1370, f_5: t_1371, f_6: t_1372, f_7: t_1373, f_8: t_1374, f_9: t_1375, f_10: t_1376 };
t_1378 = t_1335.f_1.clone();
x_1379 = k_strata_kernel_object_meta_object_put_948b4a5b_u(t_1378, v_1331.clone(), x_1377);
t_1380 = v_1331.f_0.clone();
t_1381 = __nm_cat(&*(Arc::<str>::from("rename field ")), &*(t_1380));
t_1382 = __nm_cat(&*(t_1381), &*(Arc::<str>::from(".")));
t_1383 = v_1332.f_0.clone();
t_1384 = __nm_cat(&*(t_1382), &*(t_1383));
t_1385 = __nm_cat(&*(t_1384), &*(Arc::<str>::from(" to ")));
t_1386 = v_1333.f_0.clone();
t_1387 = __nm_cat(&*(t_1385), &*(t_1386));
t_1388 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1387)) };
r_1389 = Tstd_Tuple2_19b4253f { f_0: t_1388, f_1: x_1379 };
}
_ => {
__nm_trap();
}
}
}
r_1393 = r_1389;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1390 = __f0.clone();
t_1391 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1390)) };
t_1392 = t_1335.f_1.clone();
r_1393 = Tstd_Tuple2_19b4253f { f_0: t_1391, f_1: t_1392 };
}
_ => {
__nm_trap();
}
}
}
r_1397 = r_1393;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_1394 = __f0.clone();
t_1395 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1394)) };
t_1396 = t_1335.f_1.clone();
r_1397 = Tstd_Tuple2_19b4253f { f_0: t_1395, f_1: t_1396 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1397;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_1398 = __f0.clone();
v_1399 = __f1.clone();
v_1400 = __f2.clone();
v_1401 = __f3.clone();
t_1402 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C54(v_1398.clone(), v_1399.clone(), v_1400.clone(), v_1401.clone())) };
t_1403 = k_strata_kernel_rewrite_rewrite_schema_09d560f4_u(t_1402, a0);
t_1404 = t_1403.f_0.clone();
{ let __nm_s = t_1404;
match &*__nm_s.v {
__nm_Tstrata_types_Result_af8d8444::C0(__f0) => {
v_1405 = __f0.clone();
t_1406 = t_1403.f_1.clone();
t_1407 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1408 = t_1406.f_1.clone();
t_1409 = k_std_map_get_72d7be2b_u(t_1407, t_1408, v_1398.clone());
{ let __nm_s = t_1409;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_1421 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_1410 = __f0.clone();
t_1411 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1412 = v_1410.f_2.clone();
t_1413 = k_std_map_get_57f6cd71_u(t_1411, t_1412, v_1400.clone());
{ let __nm_s = t_1413;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_1420 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1414 = __f0.clone();
t_1415 = v_1414.f_2.clone();
t_1416 = k_strata_kernel_types_FieldType_ref_target_01044950(t_1415);
{ let __nm_s = t_1416;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_1419 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_1417 = __f0.clone();
t_1418 = v_1417.f_0.clone();
r_1419 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_1418)) };
}
_ => {
__nm_trap();
}
}
}
r_1420 = r_1419;
}
_ => {
__nm_trap();
}
}
}
r_1421 = r_1420;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1421;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_1422 = v_1398.f_0.clone();
t_1423 = __nm_cat(&*(t_1422), &*(Arc::<str>::from(".")));
t_1424 = v_1400.f_0.clone();
t_1425 = __nm_cat(&*(t_1423), &*(t_1424));
t_1426 = __nm_cat(&*(t_1425), &*(Arc::<str>::from(" is not a reference")));
t_1427 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1426)) };
t_1428 = t_1403.f_1.clone();
r_1501 = Tstd_Tuple2_19b4253f { f_0: t_1427, f_1: t_1428 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_1429 = __f0.clone();
t_1430 = t_1403.f_1.clone();
t_1431 = k_strata_kernel_object_meta_object_e137fa90_u(t_1430, v_1398.clone());
{ let __nm_s = t_1431;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_1432 = __f0.clone();
t_1433 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1434 = v_1432.f_2.clone();
t_1435 = k_std_map_get_57f6cd71_u(t_1433, t_1434, v_1399.clone());
{ let __nm_s = t_1435;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_1436 = v_1398.f_0.clone();
t_1437 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_1436));
t_1438 = __nm_cat(&*(t_1437), &*(Arc::<str>::from(".")));
t_1439 = v_1399.f_0.clone();
t_1440 = __nm_cat(&*(t_1438), &*(t_1439));
t_1441 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1440)) };
t_1442 = t_1403.f_1.clone();
r_1496 = Tstd_Tuple2_19b4253f { f_0: t_1441, f_1: t_1442 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1443 = __f0.clone();
t_1444 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1445 = v_1432.f_2.clone();
x_1446 = k_std_map_remove_d05eee02_u(t_1444, t_1445, v_1399.clone());
t_1447 = v_1432.f_0.clone();
t_1448 = v_1432.f_1.clone();
t_1449 = v_1432.f_3.clone();
t_1450 = v_1432.f_4.clone();
t_1451 = v_1432.f_5.clone();
t_1452 = v_1432.f_6.clone();
t_1453 = v_1432.f_7.clone();
t_1454 = v_1432.f_8.clone();
t_1455 = v_1432.f_9.clone();
t_1456 = v_1432.f_10.clone();
x_1457 = Tstrata_types_ObjectTypeDef { f_0: t_1447, f_1: t_1448, f_2: x_1446, f_3: t_1449, f_4: t_1450, f_5: t_1451, f_6: t_1452, f_7: t_1453, f_8: t_1454, f_9: t_1455, f_10: t_1456 };
t_1458 = t_1403.f_1.clone();
x_1459 = k_strata_kernel_object_meta_object_put_948b4a5b_u(t_1458, v_1398.clone(), x_1457);
t_1460 = k_strata_kernel_object_meta_object_e137fa90_u(x_1459.clone(), v_1429.clone());
{ let __nm_s = t_1460;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_1461 = __f0.clone();
t_1462 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1463 = v_1461.f_2.clone();
t_1464 = k_strata_kernel_rewrite_moved_def_4230bcf2_u(v_1443, v_1401.clone());
x_1465 = k_std_map_insert_26864234_u(t_1462, t_1463, v_1401.clone(), t_1464);
t_1466 = v_1461.f_0.clone();
t_1467 = v_1461.f_1.clone();
t_1468 = v_1461.f_3.clone();
t_1469 = v_1461.f_4.clone();
t_1470 = v_1461.f_5.clone();
t_1471 = v_1461.f_6.clone();
t_1472 = v_1461.f_7.clone();
t_1473 = v_1461.f_8.clone();
t_1474 = v_1461.f_9.clone();
t_1475 = v_1461.f_10.clone();
x_1476 = Tstrata_types_ObjectTypeDef { f_0: t_1466, f_1: t_1467, f_2: x_1465, f_3: t_1468, f_4: t_1469, f_5: t_1470, f_6: t_1471, f_7: t_1472, f_8: t_1473, f_9: t_1474, f_10: t_1475 };
x_1477 = k_strata_kernel_object_meta_object_put_948b4a5b_u(x_1459, v_1429.clone(), x_1476);
t_1478 = v_1398.f_0.clone();
t_1479 = __nm_cat(&*(Arc::<str>::from("move field ")), &*(t_1478));
t_1480 = __nm_cat(&*(t_1479), &*(Arc::<str>::from(".")));
t_1481 = v_1399.f_0.clone();
t_1482 = __nm_cat(&*(t_1480), &*(t_1481));
t_1483 = __nm_cat(&*(t_1482), &*(Arc::<str>::from(" to ")));
t_1484 = v_1429.f_0.clone();
t_1485 = __nm_cat(&*(t_1483), &*(t_1484));
t_1486 = __nm_cat(&*(t_1485), &*(Arc::<str>::from(".")));
t_1487 = v_1401.f_0.clone();
t_1488 = __nm_cat(&*(t_1486), &*(t_1487));
t_1489 = __nm_cat(&*(t_1488), &*(Arc::<str>::from(" along ")));
t_1490 = v_1400.f_0.clone();
t_1491 = __nm_cat(&*(t_1489), &*(t_1490));
t_1492 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1491)) };
r_1495 = Tstd_Tuple2_19b4253f { f_0: t_1492, f_1: x_1477 };
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1493 = __f0.clone();
t_1494 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1493)) };
r_1495 = Tstd_Tuple2_19b4253f { f_0: t_1494, f_1: x_1459 };
}
_ => {
__nm_trap();
}
}
}
r_1496 = r_1495;
}
_ => {
__nm_trap();
}
}
}
r_1500 = r_1496;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1497 = __f0.clone();
t_1498 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1497)) };
t_1499 = t_1403.f_1.clone();
r_1500 = Tstd_Tuple2_19b4253f { f_0: t_1498, f_1: t_1499 };
}
_ => {
__nm_trap();
}
}
}
r_1501 = r_1500;
}
_ => {
__nm_trap();
}
}
}
r_1505 = r_1501;
}
__nm_Tstrata_types_Result_af8d8444::C1(__f0) => {
v_1502 = __f0.clone();
t_1503 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1502)) };
t_1504 = t_1403.f_1.clone();
r_1505 = Tstd_Tuple2_19b4253f { f_0: t_1503, f_1: t_1504 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1505;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_1506 = __f0.clone();
v_1507 = __f1.clone();
v_1508 = __f2.clone();
v_1509 = __f3.clone();
v_1510 = __f4.clone();
v_1511 = __f5.clone();
t_1512 = k_strata_kernel_object_meta_object_e137fa90_u(a0.clone(), v_1506.clone());
{ let __nm_s = t_1512;
match &*__nm_s.v {
__nm_Tstrata_types_Result_e536e12a::C0(__f0) => {
v_1513 = __f0.clone();
t_1514 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1515 = v_1513.f_2.clone();
t_1516 = k_std_map_get_57f6cd71_u(t_1514, t_1515, v_1507.clone());
{ let __nm_s = t_1516;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_1517 = v_1506.f_0.clone();
t_1518 = __nm_cat(&*(Arc::<str>::from("no field ")), &*(t_1517));
t_1519 = __nm_cat(&*(t_1518), &*(Arc::<str>::from(".")));
t_1520 = v_1507.f_0.clone();
t_1521 = __nm_cat(&*(t_1519), &*(t_1520));
t_1522 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_1521)) };
r_1555 = Tstd_Tuple2_19b4253f { f_0: t_1522, f_1: a0 };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_1523 = __f0.clone();
t_1524 = v_1523.f_0.clone();
t_1525 = v_1523.f_1.clone();
t_1526 = v_1523.f_3.clone();
t_1527 = v_1523.f_4.clone();
t_1528 = v_1523.f_5.clone();
t_1529 = v_1523.f_6.clone();
t_1530 = v_1523.f_7.clone();
t_1531 = v_1523.f_8.clone();
t_1532 = v_1523.f_9.clone();
x_1533 = Tstrata_types_FieldDef { f_0: t_1524, f_1: t_1525, f_2: v_1508, f_3: t_1526, f_4: t_1527, f_5: t_1528, f_6: t_1529, f_7: t_1530, f_8: t_1531, f_9: t_1532 };
t_1534 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1535 = v_1513.f_2.clone();
x_1536 = k_std_map_insert_26864234_u(t_1534, t_1535, v_1507.clone(), x_1533);
t_1537 = v_1513.f_0.clone();
t_1538 = v_1513.f_1.clone();
t_1539 = v_1513.f_3.clone();
t_1540 = v_1513.f_4.clone();
t_1541 = v_1513.f_5.clone();
t_1542 = v_1513.f_6.clone();
t_1543 = v_1513.f_7.clone();
t_1544 = v_1513.f_8.clone();
t_1545 = v_1513.f_9.clone();
t_1546 = v_1513.f_10.clone();
x_1547 = Tstrata_types_ObjectTypeDef { f_0: t_1537, f_1: t_1538, f_2: x_1536, f_3: t_1539, f_4: t_1540, f_5: t_1541, f_6: t_1542, f_7: t_1543, f_8: t_1544, f_9: t_1545, f_10: t_1546 };
x_1548 = k_strata_kernel_object_meta_object_put_948b4a5b_u(a0, v_1506.clone(), x_1547);
t_1549 = v_1506.f_0.clone();
t_1550 = __nm_cat(&*(Arc::<str>::from("retype field ")), &*(t_1549));
t_1551 = __nm_cat(&*(t_1550), &*(Arc::<str>::from(".")));
t_1552 = v_1507.f_0.clone();
t_1553 = __nm_cat(&*(t_1551), &*(t_1552));
t_1554 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_1553)) };
r_1555 = Tstd_Tuple2_19b4253f { f_0: t_1554, f_1: x_1548 };
}
_ => {
__nm_trap();
}
}
}
r_1558 = r_1555;
}
__nm_Tstrata_types_Result_e536e12a::C1(__f0) => {
v_1556 = __f0.clone();
t_1557 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1556)) };
r_1558 = Tstd_Tuple2_19b4253f { f_0: t_1557, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1558;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_1559 = __f0.clone();
v_1560 = __f1.clone();
t_1561 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C56(v_1559, v_1560)) };
t_1562 = k_strata_kernel_ui_apply_a2dce99c_u(a0, t_1561);
t_1563 = t_1562.f_0.clone();
{ let __nm_s = t_1563;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1564 = __f0.clone();
t_1565 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1564)) };
t_1566 = t_1562.f_1.clone();
r_1570 = Tstd_Tuple2_19b4253f { f_0: t_1565, f_1: t_1566 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1567 = __f0.clone();
t_1568 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1567)) };
t_1569 = t_1562.f_1.clone();
r_1570 = Tstd_Tuple2_19b4253f { f_0: t_1568, f_1: t_1569 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1570;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_1571 = __f0.clone();
t_1572 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C57(v_1571)) };
t_1573 = k_strata_kernel_ui_apply_a2dce99c_u(a0, t_1572);
t_1574 = t_1573.f_0.clone();
{ let __nm_s = t_1574;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1575 = __f0.clone();
t_1576 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1575)) };
t_1577 = t_1573.f_1.clone();
r_1581 = Tstd_Tuple2_19b4253f { f_0: t_1576, f_1: t_1577 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1578 = __f0.clone();
t_1579 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1578)) };
t_1580 = t_1573.f_1.clone();
r_1581 = Tstd_Tuple2_19b4253f { f_0: t_1579, f_1: t_1580 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1581;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_1582 = __f0.clone();
t_1583 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C58(v_1582)) };
t_1584 = k_strata_kernel_holds_apply_6e433a96_u(a0, t_1583);
t_1585 = t_1584.f_0.clone();
{ let __nm_s = t_1585;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1586 = __f0.clone();
t_1587 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1586)) };
t_1588 = t_1584.f_1.clone();
r_1592 = Tstd_Tuple2_19b4253f { f_0: t_1587, f_1: t_1588 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1589 = __f0.clone();
t_1590 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1589)) };
t_1591 = t_1584.f_1.clone();
r_1592 = Tstd_Tuple2_19b4253f { f_0: t_1590, f_1: t_1591 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1592;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_1593 = __f0.clone();
t_1594 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C59(v_1593)) };
t_1595 = k_strata_kernel_holds_apply_6e433a96_u(a0, t_1594);
t_1596 = t_1595.f_0.clone();
{ let __nm_s = t_1596;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1597 = __f0.clone();
t_1598 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1597)) };
t_1599 = t_1595.f_1.clone();
r_1603 = Tstd_Tuple2_19b4253f { f_0: t_1598, f_1: t_1599 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1600 = __f0.clone();
t_1601 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1600)) };
t_1602 = t_1595.f_1.clone();
r_1603 = Tstd_Tuple2_19b4253f { f_0: t_1601, f_1: t_1602 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1603;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_1604 = __f0.clone();
t_1605 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C60(v_1604)) };
t_1606 = k_strata_kernel_duties_apply_7a459ef0_u(a0, t_1605);
t_1607 = t_1606.f_0.clone();
{ let __nm_s = t_1607;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1608 = __f0.clone();
t_1609 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1608)) };
t_1610 = t_1606.f_1.clone();
r_1614 = Tstd_Tuple2_19b4253f { f_0: t_1609, f_1: t_1610 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1611 = __f0.clone();
t_1612 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1611)) };
t_1613 = t_1606.f_1.clone();
r_1614 = Tstd_Tuple2_19b4253f { f_0: t_1612, f_1: t_1613 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1614;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_1615 = __f0.clone();
t_1616 = Tstrata_types_SchemaChange { v: Arc::new(__nm_Tstrata_types_SchemaChange::C61(v_1615)) };
t_1617 = k_strata_kernel_duties_apply_7a459ef0_u(a0, t_1616);
t_1618 = t_1617.f_0.clone();
{ let __nm_s = t_1618;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
v_1619 = __f0.clone();
t_1620 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(v_1619)) };
t_1621 = t_1617.f_1.clone();
r_1625 = Tstd_Tuple2_19b4253f { f_0: t_1620, f_1: t_1621 };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
v_1622 = __f0.clone();
t_1623 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(v_1622)) };
t_1624 = t_1617.f_1.clone();
r_1625 = Tstd_Tuple2_19b4253f { f_0: t_1623, f_1: t_1624 };
}
_ => {
__nm_trap();
}
}
}
r_1626 = r_1625;
}
_ => {
__nm_trap();
}
}
}
return r_1626;
}

pub fn k_strata_kernel_transition_field_needs_1e1a2bd2_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Set_434a496e, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstd_Map_53439446) -> Tstd_Set_434a496e {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_14: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_23: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_24: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_25: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_26: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_27: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_28: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_31: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_32: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_38: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_39: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_40: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_41: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_42: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_UniqueDef>> = Arc::new(Vec::new());
let mut t_44: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_45: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut t_49: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_50: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_51: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_52: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut t_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut v_57: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_58: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_59: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_60: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: u8 = 0u8;
let mut t_63: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_64: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut r_65: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut r_66: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut r_67: Tstd_Option_d7450b5e = Tstd_Option_d7450b5e::__nm_zero();
let mut v_68: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_69: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_70: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_71: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_72: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a2.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_72 = a1;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_3 = __f0.clone();
t_4 = k_std_map_entries_53c3aff2(a3.clone());
t_5 = a1;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.transition.field_needs");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = v_3.f_2.clone();
t_12 = t_6.f_0.clone();
t_13 = k_std_map_get_57f6cd71_u(t_10, t_11, t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_41 = t_5;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_14 = __f0.clone();
t_15 = v_14.f_4.clone();
t_16 = t_6.f_1.clone();
t_17 = k_strata_kernel_types_Value_is_null_1f043704(t_16);
t_18 = ((t_17) ^ (1u8));
t_19 = ((t_15) & (t_18));
if (t_19) != 0 {
t_20 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_21 = t_6.f_0.clone();
t_22 = t_6.f_1.clone();
t_23 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(a2.clone(), t_21, t_22)) };
r_24 = k_std_set_insert_cc1161f9_u(t_20, t_5, t_23);
} else {
r_24 = t_5;
}
x_25 = r_24;
t_26 = v_14.f_2.clone();
t_27 = k_strata_kernel_types_FieldType_ref_target_01044950(t_26);
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_39 = x_25;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_28 = __f0.clone();
t_29 = t_6.f_1.clone();
t_30 = k_strata_kernel_types_refs_in_8ba8161a(t_29);
t_31 = x_25;
t_33 = 0u64;
t_34 = (t_30.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.transition.field_needs");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_30[__nm_ix(t_33)].clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_37 = v_28.f_0.clone();
t_38 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_37, t_32)) };
t_31 = k_std_set_insert_cc1161f9_u(t_36, t_31, t_38);
t_33 = (t_33).wrapping_add(1u64);
}
r_39 = t_31;
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
r_41 = x_40;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_41;
t_7 = (t_7).wrapping_add(1u64);
}
x_42 = t_5;
t_43 = k_strata_kernel_definitions_uniques_78652d1e(v_3);
t_44 = x_42;
t_46 = 0u64;
t_47 = (t_43.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.transition.field_needs");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = t_43[__nm_ix(t_46)].clone();
t_49 = t_45.f_1.clone();
t_50 = k_std_map_empty_4af37d18();
t_51 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_50)) };
t_52 = t_51;
t_54 = 0u64;
t_55 = (t_49.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.transition.field_needs");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_49[__nm_ix(t_54)].clone();
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_d7450b5e::C0 => {
r_67 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C0) };
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_57 = __f0.clone();
t_58 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_59 = k_std_map_get_3d9cea3a_u(t_58, a3.clone(), t_53.clone());
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_c822ccc5::C0 => {
r_66 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C0) };
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
v_60 = __f0.clone();
t_61 = k_strata_kernel_types_Value_is_null_1f043704(v_60.clone());
t_62 = ((t_61) ^ (1u8));
if (t_62) != 0 {
t_63 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_64 = k_std_map_insert_a112722b_u(t_63, v_57, t_53, v_60);
r_65 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C1(t_64)) };
} else {
r_65 = Tstd_Option_d7450b5e { v: Arc::new(__nm_Tstd_Option_d7450b5e::C0) };
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
t_52 = r_67;
t_54 = (t_54).wrapping_add(1u64);
}
{ let __nm_s = t_52;
match &*__nm_s.v {
__nm_Tstd_Option_d7450b5e::C0 => {
r_71 = t_44;
}
__nm_Tstd_Option_d7450b5e::C1(__f0) => {
v_68 = __f0.clone();
t_69 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_70 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C4(a2.clone(), v_68)) };
r_71 = k_std_set_insert_cc1161f9_u(t_69, t_44, t_70);
}
_ => {
__nm_trap();
}
}
}
t_44 = r_71;
t_46 = (t_46).wrapping_add(1u64);
}
r_72 = t_44;
}
_ => {
__nm_trap();
}
}
}
return r_72;
}

pub fn k_strata_kernel_transition_needs_dd0853ce_u(mut a0: Tstd_Option_7beab53f, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_4: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_5: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut x_12: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_13: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_14: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut x_15: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_16: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_21: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_22: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_23: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_24: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_25: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_26: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_27: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_36: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_37: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_39: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_40: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_41: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_42: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_43: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_44: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_46: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_48: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_50: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_54: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_55: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_56: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_57: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_58: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_59: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_60: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_62: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_63: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_64: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_65: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_66: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_67: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_68: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_69: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_70: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_71: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_73: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_75: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_76: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_77: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_78: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_79: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_80: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_81: Arc<str> = Arc::<str>::from("");
let mut v_82: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_83: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_84: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_85: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_86: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_87: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_88: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_90: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_91: Arc<str> = Arc::<str>::from("");
let mut v_92: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_93: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_94: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_97: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_100: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_101: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_102: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_103: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_104: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_105: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_107: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_108: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_109: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_110: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_111: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_112: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_113: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut t_114: u64 = 0u64;
let mut t_115: u64 = 0u64;
let mut t_117: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_118: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_119: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_120: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_121: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_124: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_125: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_126: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_127: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_128: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_129: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_130: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_131: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_132: u64 = 0u64;
let mut t_133: u64 = 0u64;
let mut t_135: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_136: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_137: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_138: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_139: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_140: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_141: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_142: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_143: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_144: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_145: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_146: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_147: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_148: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_149: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_150: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_151: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_152: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_153: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_154: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_155: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_156: u64 = 0u64;
let mut v_157: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_158: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_161: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_162: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_163: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_164: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_165: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_166: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_167: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_168: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_169: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_170: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_171: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_172: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_173: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_174: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_175: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_176: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_177: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_178: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_179: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_180: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_181: Big = Big::default();
let mut t_182: u32 = 0u32;
let mut t_183: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_184: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_185: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_186: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_187: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_188: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_189: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_190: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_191: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_193: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_194: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_195: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_196: u64 = 0u64;
let mut v_197: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_198: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_199: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_200: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_201: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_202: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_203: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_204: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_205: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_206: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_207: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_208: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_209: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_210: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_211: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
r_211 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_0 = __f0.clone();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
t_6 = v_0.clone();
t_8 = 0u64;
t_9 = (v_3.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = v_3[__nm_ix(t_8)].clone();
t_11 = k_strata_kernel_transition_apply_change_fec3a354_u(t_6, t_7);
t_6 = t_11.f_1.clone();
t_8 = (t_8).wrapping_add(1u64);
}
x_12 = t_6;
t_13 = k_strata_kernel_transition_touched_objects_1e17e29f_u(v_0.clone(), v_3.clone());
x_14 = k_std_set_elements_f0e6db89(t_13);
x_15 = k_std_set_empty_e303dcfe();
t_16 = x_15;
t_18 = 0u64;
t_19 = (x_14.len() as u64);
'l_L_20: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
t_17 = x_14[__nm_ix(t_18)].clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_22 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_23 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_24 = v_0.f_1.clone();
t_25 = k_std_map_get_72d7be2b_u(t_23, t_24, t_17.clone());
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_41 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_2.clone();
t_28 = k_std_map_values_e3472a93(t_27);
t_29 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
t_35 = t_31.f_2.clone();
t_36 = k_strata_kernel_types_FieldType_ref_target_01044950(t_35);
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_40 = t_30;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_37 = __f0.clone();
t_38 = v_37.f_0.clone();
t_39 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_38)) };
r_40 = { let mut __t = t_30; let __v = t_39; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_30 = r_40;
t_32 = (t_32).wrapping_add(1u64);
}
r_41 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_42 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_43 = x_12.f_1.clone();
t_44 = k_std_map_get_72d7be2b_u(t_42, t_43, t_17.clone());
{ let __nm_s = t_44;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_60 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_45 = __f0.clone();
t_46 = v_45.f_2.clone();
t_47 = k_std_map_values_e3472a93(t_46);
t_48 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_49 = t_48;
t_51 = 0u64;
t_52 = (t_47.len() as u64);
'l_L_53: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_51) >= (t_52)) as u8)) != 0 {
break 'l_L_53;
} else {
}
t_50 = t_47[__nm_ix(t_51)].clone();
t_54 = t_50.f_2.clone();
t_55 = k_strata_kernel_types_FieldType_ref_target_01044950(t_54);
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_59 = t_49;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_56 = __f0.clone();
t_57 = v_56.f_0.clone();
t_58 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_57)) };
r_59 = { let mut __t = t_49; let __v = t_58; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_49 = r_59;
t_51 = (t_51).wrapping_add(1u64);
}
r_60 = t_49;
}
_ => {
__nm_trap();
}
}
}
t_61 = k_std_array_concat_9cd32787_u(r_41, r_60);
t_62 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_17)) };
t_63 = { let mut __t = t_61; let __v = t_62; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
t_64 = k_std_set_of_array_e6506419_u(t_22, t_63);
t_16 = k_std_set_union_14dbc0a2_u(t_21, t_16, t_64);
t_18 = (t_18).wrapping_add(1u64);
}
x_65 = t_16;
t_66 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_67 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_68 = k_strata_kernel_ledger_schema_change_needs_d698a0c7(v_3.clone());
t_69 = k_std_set_of_array_e6506419_u(t_67, t_68);
x_70 = k_std_set_union_14dbc0a2_u(t_66, x_65, t_69);
x_71 = k_strata_kernel_summary_schema_change_need_46481072_u(v_0, x_12, x_70);
r_210 = k_strata_kernel_object_meta_removal_needs_b74e1e80_u(v_3, x_71);
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
v_77 = __f3.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
v_92 = __f2.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_93 = __f0.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_94 = __f0.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
t_97 = k_std_set_empty_e303dcfe();
r_210 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_0, t_97, v_95, v_96);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_98 = __f0.clone();
v_99 = __f1.clone();
v_100 = __f2.clone();
v_101 = __f3.clone();
t_102 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_103 = k_std_set_empty_e303dcfe();
t_104 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_98.clone(), v_99.clone())) };
x_105 = k_std_set_insert_cc1161f9_u(t_102, t_103, t_104);
t_106 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_107 = k_std_set_empty_e303dcfe();
t_108 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_98.clone(), v_99.clone())) };
t_109 = k_std_set_insert_cc1161f9_u(t_106, t_107, t_108);
x_110 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_0.clone(), t_109, v_98.clone(), v_100);
t_111 = k_strata_kernel_computed_dependents_75365040_u(v_0, v_98);
t_112 = x_110;
t_114 = 0u64;
t_115 = (t_111.len() as u64);
'l_L_116: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_114) >= (t_115)) as u8)) != 0 {
break 'l_L_116;
} else {
}
t_113 = t_111[__nm_ix(t_114)].clone();
t_117 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_118 = t_113.f_0.clone();
t_119 = t_113.f_1.clone();
t_120 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_99.clone())) };
t_121 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_118, t_119, t_120)) };
t_112 = k_std_set_insert_cc1161f9_u(t_117, t_112, t_121);
t_114 = (t_114).wrapping_add(1u64);
}
r_210 = t_112;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
v_124 = __f2.clone();
t_125 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_126 = k_std_set_empty_e303dcfe();
t_127 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_122.clone(), v_123.clone())) };
x_128 = k_std_set_insert_cc1161f9_u(t_125, t_126, t_127);
t_129 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(v_0, v_122);
t_130 = x_128;
t_132 = 0u64;
t_133 = (t_129.len() as u64);
'l_L_134: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_132) >= (t_133)) as u8)) != 0 {
break 'l_L_134;
} else {
}
t_131 = t_129[__nm_ix(t_132)].clone();
t_135 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_136 = t_131.f_0.clone();
t_137 = t_136.f_0.clone();
t_138 = t_131.f_1.clone();
t_139 = t_138.f_0.clone();
t_140 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_123.clone())) };
t_141 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_137, t_139, t_140)) };
t_130 = k_std_set_insert_cc1161f9_u(t_135, t_130, t_141);
t_132 = (t_132).wrapping_add(1u64);
}
r_210 = t_130;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_142 = __f0.clone();
v_143 = __f1.clone();
v_144 = __f2.clone();
v_145 = __f3.clone();
v_146 = __f4.clone();
t_147 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_148 = k_std_set_empty_e303dcfe();
t_149 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_150 = k_strata_kernel_erasure_needs_89af55e5_u(v_0, a1);
t_151 = k_std_set_of_array_e6506419_u(t_149, t_150);
r_210 = k_std_set_union_14dbc0a2_u(t_147, t_148, t_151);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
v_155 = __f3.clone();
v_156 = __f4.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_157 = __f0.clone();
v_158 = __f1.clone();
v_159 = __f2.clone();
t_160 = k_std_set_empty_e303dcfe();
r_210 = k_strata_kernel_operations_needs_ab004dea_u(v_0, v_157, v_158, t_160);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_161 = __f0.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_162 = __f0.clone();
r_210 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_163 = __f0.clone();
v_164 = __f1.clone();
t_165 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_166 = k_std_set_empty_e303dcfe();
t_167 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_168 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_163, v_164);
t_169 = k_std_set_of_array_e6506419_u(t_167, t_168);
r_210 = k_std_set_union_14dbc0a2_u(t_165, t_166, t_169);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_170 = __f0.clone();
v_171 = __f1.clone();
t_172 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_173 = k_std_set_empty_e303dcfe();
t_174 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_175 = k_strata_kernel_retention_needs_28aea3e9_u(v_0, a1);
t_176 = k_std_set_of_array_e6506419_u(t_174, t_175);
r_210 = k_std_set_union_14dbc0a2_u(t_172, t_173, t_176);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_177 = __f0.clone();
v_178 = __f1.clone();
t_179 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_180 = k_std_set_empty_e303dcfe();
t_181 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_181.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_181.clone())))) != 0 {
__nm_fail("strata.kernel.transition.needs", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_182 = ((__nm_btos(t_181)) as u32);
t_183 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(v_177, v_178, t_182)) };
r_210 = k_std_set_insert_cc1161f9_u(t_179, t_180, t_183);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_184 = __f0.clone();
v_185 = __f1.clone();
v_186 = __f2.clone();
t_187 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_188 = k_std_set_empty_e303dcfe();
t_189 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_190 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_0)) };
t_191 = k_strata_kernel_holds_intent_of_c57e0e9d(v_184);
t_192 = k_strata_kernel_transition_needs_dd0853ce_u(t_190, t_191);
t_193 = k_std_set_of_array_e6506419_u(t_189, t_192);
r_210 = k_std_set_union_14dbc0a2_u(t_187, t_188, t_193);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_194 = __f0.clone();
v_195 = __f1.clone();
v_196 = __f2.clone();
v_197 = __f3.clone();
t_198 = k_strata_kernel_holds_needs_of_f44f386c_u(v_0.clone(), v_194);
{ let __nm_s = t_198;
match &*__nm_s.v {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_206 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_199 = __f0.clone();
t_200 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_201 = k_std_set_empty_e303dcfe();
t_202 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_203 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_0)) };
t_204 = k_strata_kernel_transition_needs_dd0853ce_u(t_203, v_199);
t_205 = k_std_set_of_array_e6506419_u(t_202, t_204);
r_206 = k_std_set_union_14dbc0a2_u(t_200, t_201, t_205);
}
_ => {
__nm_trap();
}
}
}
r_210 = r_206;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_207 = __f0.clone();
v_208 = __f1.clone();
v_209 = __f2.clone();
r_210 = k_std_set_empty_e303dcfe();
}
_ => {
__nm_trap();
}
}
}
r_211 = k_std_set_elements_51b64cf8(r_210);
}
_ => {
__nm_trap();
}
}
}
return r_211;
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_refine_needs_69ac52d8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_7: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_8: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_23: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_30: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_31: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_37: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_41: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_42: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_43: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut t_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_55: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_56: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_57: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_58: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_59: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_60: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_63: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_64: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_65: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_66: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_67: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_68: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_69: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_70: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_71: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_72: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_73: u64 = 0u64;
let mut v_74: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_75: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_76: Arc<str> = Arc::<str>::from("");
let mut v_77: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_79: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_80: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_81: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_82: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_87: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_88: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_89: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_90: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut v_91: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_92: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_93: u64 = 0u64;
let mut v_94: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_95: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_96: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_97: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_98: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_102: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_103: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_103 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
v_29 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_30 = __f0.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_31 = __f0.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
v_37 = __f3.clone();
t_38 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_3.clone(), v_34.clone(), v_35);
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_60 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
t_40 = k_std_map_entries_53c3aff2(v_36);
t_41 = v_39.f_6.clone();
t_42 = t_41;
t_44 = 0u64;
t_45 = (t_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.transition.refine_needs");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_40[__nm_ix(t_44)].clone();
t_47 = t_43.f_1.clone();
t_48 = k_strata_kernel_types_Value_is_null_1f043704(t_47);
t_49 = ((t_48) ^ (1u8));
if (t_49) != 0 {
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = t_43.f_0.clone();
t_52 = t_43.f_1.clone();
r_55 = k_std_map_insert_a112722b_u(t_50, t_42, t_51, t_52);
} else {
t_53 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_54 = t_43.f_0.clone();
r_55 = k_std_map_remove_2e3a8cee_u(t_53, t_42, t_54);
}
t_42 = r_55;
t_44 = (t_44).wrapping_add(1u64);
}
x_56 = t_42;
x_57 = k_std_set_empty_e303dcfe();
t_58 = v_3.f_5.clone();
t_59 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(t_58, x_57, v_34, x_56);
r_60 = k_std_set_elements_51b64cf8(t_59);
}
_ => {
__nm_trap();
}
}
}
r_102 = r_60;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
v_66 = __f2.clone();
v_67 = __f3.clone();
v_68 = __f4.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
v_71 = __f2.clone();
v_72 = __f3.clone();
v_73 = __f4.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
r_102 = k_strata_kernel_operations_refine_needs_94e8277f_u(v_3, v_74, v_75);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_77 = __f0.clone();
t_78 = v_3.f_0.clone();
r_102 = k_strata_kernel_ledger_intent_needs_b95cc166_u(t_78, v_77);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_79 = __f0.clone();
t_80 = v_3.f_0.clone();
r_102 = k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(t_80, v_79);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_102 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_81, v_82);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
v_89 = __f2.clone();
t_90 = k_strata_kernel_holds_intent_of_c57e0e9d(v_87);
r_102 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, t_90);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
v_93 = __f2.clone();
v_94 = __f3.clone();
t_95 = v_3.f_5.clone();
t_96 = k_strata_kernel_holds_needs_of_f44f386c_u(t_95, v_91);
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_98 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_97 = __f0.clone();
r_98 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, v_97);
}
_ => {
__nm_trap();
}
}
}
r_102 = r_98;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
r_103 = r_102;
}
_ => {
__nm_trap();
}
}
}
return r_103;
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_5: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_6: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_28: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_29: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_34: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_35: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_36: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_38: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_39: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_40: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_41: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_45: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_49: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_50: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_52: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_53: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_54: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_55: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_56: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_57: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_58: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_60: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_61: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_62: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_63: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_64: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_65: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_66: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_67: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_68: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_69: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_70: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_71: u64 = 0u64;
let mut v_72: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_73: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_74: Arc<str> = Arc::<str>::from("");
let mut v_75: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_76: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_77: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_78: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_79: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_80: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_85: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_86: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_87: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_88: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut v_89: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_90: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_91: u64 = 0u64;
let mut v_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_93: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_94: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_95: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_96: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_97: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_98: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_100: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_101: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut tcp_a0: Tstrata_types_State = Tstrata_types_State::__nm_zero();
let mut tcp_a1: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
'l_tail: loop {
__nm_tick("strata.kernel.transition.refine_needs");
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_101 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
v_12 = __f3.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_28 = __f0.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_29 = __f0.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
t_36 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_1.clone(), v_32.clone(), v_33);
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_58 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_37 = __f0.clone();
t_38 = k_std_map_entries_53c3aff2(v_34);
t_39 = v_37.f_6.clone();
t_40 = t_39;
t_42 = 0u64;
t_43 = (t_38.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.transition.refine_needs");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_38[__nm_ix(t_42)].clone();
t_45 = t_41.f_1.clone();
t_46 = k_strata_kernel_types_Value_is_null_1f043704(t_45);
t_47 = ((t_46) ^ (1u8));
if (t_47) != 0 {
t_48 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_49 = t_41.f_0.clone();
t_50 = t_41.f_1.clone();
r_53 = k_std_map_insert_a112722b_u(t_48, t_40, t_49, t_50);
} else {
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_52 = t_41.f_0.clone();
r_53 = k_std_map_remove_2e3a8cee_u(t_51, t_40, t_52);
}
t_40 = r_53;
t_42 = (t_42).wrapping_add(1u64);
}
x_54 = t_40;
x_55 = k_std_set_empty_e303dcfe();
t_56 = v_1.f_5.clone();
t_57 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(t_56, x_55, v_32, x_54);
r_58 = k_std_set_elements_51b64cf8(t_57);
}
_ => {
__nm_trap();
}
}
}
r_100 = r_58;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_59 = __f0.clone();
v_60 = __f1.clone();
v_61 = __f2.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
v_65 = __f3.clone();
v_66 = __f4.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
v_69 = __f2.clone();
v_70 = __f3.clone();
v_71 = __f4.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
v_74 = __f2.clone();
r_100 = k_strata_kernel_operations_refine_needs_94e8277f_u(v_1, v_72, v_73);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_75 = __f0.clone();
t_76 = v_1.f_0.clone();
r_100 = k_strata_kernel_ledger_intent_needs_b95cc166_u(t_76, v_75);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_77 = __f0.clone();
t_78 = v_1.f_0.clone();
r_100 = k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(t_78, v_77);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
r_100 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_79, v_80);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
v_87 = __f2.clone();
t_88 = k_strata_kernel_holds_intent_of_c57e0e9d(v_85);
tcp_a0 = a0;
tcp_a1 = t_88;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
v_91 = __f2.clone();
v_92 = __f3.clone();
t_93 = v_1.f_5.clone();
t_94 = k_strata_kernel_holds_needs_of_f44f386c_u(t_93, v_89);
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_96 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_95 = __f0.clone();
tcp_a0 = a0;
tcp_a1 = v_95;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
_ => {
__nm_trap();
}
}
}
r_100 = r_96;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
v_99 = __f2.clone();
r_100 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
}
_ => {
__nm_trap();
}
}
}
return r_101;
}
}

pub fn k_strata_kernel_transition_touched_objects_1e17e29f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Set_ea0251ef {
let mut t_0: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_1: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_11: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_12: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_13: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_14: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_17: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_23: u8 = 0u8;
let mut t_24: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_27: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_28: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_34: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_36: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_37: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_39: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_40: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_41: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_42: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_45: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_46: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_47: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_48: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_49: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_50: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_51: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_52: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_53: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_54: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_55: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_56: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_61: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_62: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_63: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_64: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_65: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_66: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_67: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_68: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_70: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: u8 = 0u8;
let mut v_83: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_84: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_85: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_86: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_87: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_88: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_89: Arc<str> = Arc::<str>::from("");
let mut v_90: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_91: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_98: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_99: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_105: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_106: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_107: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_108: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_109: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_110: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_111: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_112: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_113: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_114: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut r_115: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut r_116: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut x_117: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_118: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_119: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_121: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut v_122: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_123: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_124: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_127: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_128: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut v_129: Arc<str> = Arc::<str>::from("");
let mut v_130: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_131: Arc<str> = Arc::<str>::from("");
let mut v_132: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_133: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_134: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_135: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_136: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_0 = k_std_set_empty_a40026b3();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.transition.touched_objects");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_11 = k_std_set_insert_05310601_u(t_10, t_1, v_8);
t_12 = v_9.f_2.clone();
t_13 = k_strata_kernel_types_FieldType_ref_target_01044950(t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_17 = x_11;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_16 = v_14.f_0.clone();
r_17 = k_std_set_insert_05310601_u(t_15, x_11, t_16);
}
_ => {
__nm_trap();
}
}
}
r_136 = r_17;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
v_20 = __f2.clone();
v_21 = __f3.clone();
v_22 = __f4.clone();
v_23 = __f5.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_set_insert_05310601_u(t_25, t_1, v_18);
r_136 = k_std_set_insert_05310601_u(t_24, t_26, v_21);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
t_29 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_29, t_1, v_27);
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_32, t_1, v_30);
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_35, t_1, v_33);
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_36 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_39 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_40 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_41 = __f0.clone();
t_42 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_43 = v_41.f_1.clone();
r_136 = k_std_set_insert_05310601_u(t_42, t_1, t_43);
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_44 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_45 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_46 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_47 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_48 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_49 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_50 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_51 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_52 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_53 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_54 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_57, t_1, v_55);
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_60, t_1, v_58);
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_61 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_62 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_63 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_64 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_65 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_66 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_67 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_68 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_71 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_74 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_77 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_80 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_83 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_84 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_85 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_86 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_87 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_88 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_89 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_90 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_91 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_94 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_95 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_96 = __f0.clone();
v_97 = __f1.clone();
v_98 = __f2.clone();
t_99 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_99, t_1, v_96);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
v_102 = __f2.clone();
v_103 = __f3.clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_105 = k_std_set_insert_05310601_u(t_104, t_1, v_100.clone());
t_106 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_107 = a0.f_1.clone();
x_108 = k_std_map_get_72d7be2b_u(t_106, t_107, v_100);
{ let __nm_s = x_108;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_116 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_109 = __f0.clone();
t_110 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_111 = v_109.f_2.clone();
x_112 = k_std_map_get_57f6cd71_u(t_110, t_111, v_102);
{ let __nm_s = x_112;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_115 = Tstd_Option_7c596d00 { v: Arc::new(__nm_Tstd_Option_7c596d00::C0) };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_113 = __f0.clone();
t_114 = v_113.f_2.clone();
r_115 = k_strata_kernel_types_FieldType_ref_target_01044950(t_114);
}
_ => {
__nm_trap();
}
}
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
x_117 = r_116;
{ let __nm_s = x_117;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_121 = x_105;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_118 = __f0.clone();
t_119 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_120 = v_118.f_0.clone();
r_121 = k_std_set_insert_05310601_u(t_119, x_105, t_120);
}
_ => {
__nm_trap();
}
}
}
r_136 = r_121;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_122 = __f0.clone();
v_123 = __f1.clone();
v_124 = __f2.clone();
v_125 = __f3.clone();
v_126 = __f4.clone();
v_127 = __f5.clone();
t_128 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_136 = k_std_set_insert_05310601_u(t_128, t_1, v_122);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_129 = __f0.clone();
v_130 = __f1.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_131 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_132 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_133 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_134 = __f0.clone();
r_136 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_135 = __f0.clone();
r_136 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_136;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

