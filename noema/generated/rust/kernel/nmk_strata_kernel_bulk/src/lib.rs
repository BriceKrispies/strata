#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_char_cyc_2::*;
use nmk_std_char_cyc_3::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_f64::*;
use nmk_std_int::*;
use nmk_std_json::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_fn::*;
use nmk_strata_kernel_activation::*;
use nmk_strata_kernel_agents_cyc_1::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_agents_cyc_5::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

#[derive(Clone)]
pub struct Tstrata_kernel_bulk_BatchSpec {
pub f_0: Tstrata_kernel_bulk_BulkKind,
pub f_1: Tstrata_types_ObjectTypeId,
pub f_2: u32,
}

impl Tstrata_kernel_bulk_BatchSpec {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_bulk_BatchSpec { f_0: Tstrata_kernel_bulk_BulkKind { v: Arc::new(__nm_Tstrata_kernel_bulk_BulkKind::C0) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_2: 0u32 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_bulk_BulkKind {
C0,
C1,
C2,
}
#[derive(Clone)]
pub struct Tstrata_kernel_bulk_BulkKind { pub v: Arc<__nm_Tstrata_kernel_bulk_BulkKind> }

impl Tstrata_kernel_bulk_BulkKind {
#[inline(never)]
pub fn __nm_zero() -> Self { __nm_c560e07706b0af821() }
}

pub fn k_strata_kernel_bulk_BulkKind_name_e60d307d(mut a0: Tstrata_kernel_bulk_BulkKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_bulk_BulkKind::C0 => {
r_0 = __nm_t23d7db25b985c33e();
}
__nm_Tstrata_kernel_bulk_BulkKind::C1 => {
r_0 = __nm_t01746a8fe66e4179();
}
__nm_Tstrata_kernel_bulk_BulkKind::C2 => {
r_0 = __nm_tbc12133b4738341a();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u(mut a0: Tstrata_kernel_bulk_BulkKind, mut a1: Tstrata_types_Intent) -> Tstd_Option_e247e6e2 {
let mut r_207: Tstd_Option_e247e6e2;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_bulk_BulkKind::C0 => {
let mut r_68: Tstd_Option_e247e6e2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
let mut v_28: Tstrata_types_ObjectTypeId;
v_28 = __f0;
r_68 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_28)) };
}
_ => {
r_68 = __nm_c6a9e8e51cbb18f01();
}
}
}
r_207 = r_68;
}
__nm_Tstrata_kernel_bulk_BulkKind::C1 => {
let mut r_137: Tstd_Option_e247e6e2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
let mut v_99: Tstrata_types_ObjectTypeId;
v_99 = __f0;
r_137 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_99)) };
}
_ => {
r_137 = __nm_c6a9e8e51cbb18f01();
}
}
}
r_207 = r_137;
}
__nm_Tstrata_kernel_bulk_BulkKind::C2 => {
let mut r_206: Tstd_Option_e247e6e2;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
let mut v_172: Tstrata_types_ObjectTypeId;
v_172 = __f0;
r_206 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_172)) };
}
_ => {
r_206 = __nm_c6a9e8e51cbb18f01();
}
}
}
r_207 = r_206;
}
_ => {
__nm_trap();
}
}
}
return r_207;
}

pub fn k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(mut a0: u8) -> u32 {
return 1000u32;
}

pub fn k_strata_kernel_bulk_advance_ff96885e_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_TransitionResult) -> Tstd_Tuple2_2e382d75 {
let mut t_17: Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>;
let mut t_18: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_19: u8;
let mut t_20: u8;
let mut t_21: Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> u8>>;
let mut t_22: Tstd_Option_41bef1c5;
let mut t_23: Tstd_Option_41bef1c5;
let mut t_24: u8;
let mut t_25: u8;
let mut t_26: u8;
let mut r_81: Tstd_Tuple2_2e382d75;
t_17 = { (Arc::new(move |_a0: Tstrata_types_DeltaOp| -> u8 { k_strata_kernel_bulk_advance_ff96885e_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>) };
t_18 = a1.f_0.f_5.clone();
t_19 = k_std_array_all_889fc168_u(t_17, t_18);
t_20 = ((t_19) ^ (1u8));
t_21 = { (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(Tstrata_types_StateRevision) -> u8> { k_strata_types_StateRevision_eq_1e628264(_a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> u8>>) };
t_22 = a1.f_0.f_1.clone();
t_23 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C1(a0.f_2.clone())) };
t_24 = k_std_Option_eq_2df30ebb_u(t_21, t_22, t_23);
t_25 = ((t_24) ^ (1u8));
t_26 = ((t_20) | (t_25));
if (t_26) != 0 {
let mut t_27: Tstd_Option_6085bea9;
let mut t_28: Tstrata_types_Result_11ae3666;
let mut r_33: Tstd_Tuple2_2e382d75;
t_27 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(a0.clone())) };
t_28 = k_strata_kernel_transition_apply_delta_42a1018f_u(t_27, a1.f_0);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
let mut v_29: Tstrata_types_TenantState;
let mut t_30: Tstrata_types_Result_bf6b37d9;
v_29 = __f0;
t_30 = k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8();
r_33 = Tstd_Tuple2_2e382d75 { f_0: t_30, f_1: v_29 };
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
let mut v_31: Tstrata_types_DomainError;
let mut t_32: Tstrata_types_Result_bf6b37d9;
v_31 = __f0;
t_32 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_31)) };
r_33 = Tstd_Tuple2_2e382d75 { f_0: t_32, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_33;
} else {
let mut t_34: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_35: Tstd_Map_4bb70482;
let mut t_37: u64;
let mut t_38: u64;
let mut x_75: Tstd_Map_4bb70482;
let mut t_76: Tstrata_types_Result_bf6b37d9;
let mut t_77: Tstrata_types_StateRevision;
let mut t_78: u64;
let mut t_79: u64;
let mut t_80: Tstrata_types_TenantState;
t_34 = a1.f_0.f_5.clone();
t_35 = a0.f_7;
t_37 = 0u64;
t_38 = (t_34.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.bulk.advance");
let mut t_36: Tstrata_types_DeltaOp;
let mut r_74: Tstd_Map_4bb70482;
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = t_34[__nm_ix(t_37)].clone();
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
let mut v_44: Tstrata_types_Record;
let mut t_45: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_46: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_47: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_48: Tstd_Option_91f6afcc;
let mut r_50: Tstd_Map_b6bfd7da;
let mut t_51: Tstd_Map_b6bfd7da;
v_44 = __f0;
t_45 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_46 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_47 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_48 = k_std_map_get_c0f25c9a_u(t_47, t_35.clone(), v_44.f_1.clone());
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_50 = k_std_map_empty_cca1c725();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_49: Tstd_Map_b6bfd7da;
v_49 = __f0;
r_50 = v_49;
}
_ => {
__nm_trap();
}
}
}
t_51 = k_std_map_insert_7a9d6b06_u(t_46, r_50, v_44.f_0.clone(), v_44.clone());
r_74 = k_std_map_insert_f262bfb6_u(t_45, t_35, v_44.f_1, t_51);
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
let mut v_52: Tstrata_types_ObjectTypeId;
let mut v_53: Tstrata_types_RecordId;
let mut t_54: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_55: Tstd_Option_91f6afcc;
let mut r_65: Tstd_Map_4bb70482;
v_52 = __f0;
v_53 = __f1;
t_54 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_55 = k_std_map_get_c0f25c9a_u(t_54, t_35.clone(), v_52.clone());
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_65 = t_35;
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_56: Tstd_Map_b6bfd7da;
let mut t_57: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut x_58: Tstd_Map_b6bfd7da;
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: u8;
let mut r_64: Tstd_Map_4bb70482;
v_56 = __f0;
t_57 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
x_58 = k_std_map_remove_de2b604d_u(t_57, v_56, v_53);
t_59 = k_std_map_size_83c467e1(x_58.clone());
t_60 = Big::S(0i64);
t_61 = __nm_beq(t_59, t_60);
if (t_61) != 0 {
let mut t_62: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
t_62 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_64 = k_std_map_remove_b207105e_u(t_62, t_35, v_52);
} else {
let mut t_63: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
t_63 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
r_64 = k_std_map_insert_f262bfb6_u(t_63, t_35, v_52, x_58);
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_74 = r_65;
}
_ => {
r_74 = t_35;
}
}
}
t_35 = r_74;
t_37 = (t_37).wrapping_add(1u64);
}
x_75 = t_35;
t_76 = k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8();
t_77 = a1.f_0.f_2.clone();
t_78 = a1.f_0.f_3.clone();
t_79 = a1.f_0.f_4;
t_80 = Tstrata_types_TenantState { f_0: a0.f_0, f_1: a0.f_1, f_2: t_77, f_3: t_78, f_4: t_79, f_5: a0.f_5, f_6: a0.f_6, f_7: x_75, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10 };
r_81 = Tstd_Tuple2_2e382d75 { f_0: t_76, f_1: t_80 };
}
return r_81;
}

fn k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8() -> Tstrata_types_Result_bf6b37d9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8, k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8__nm_init)) }

pub fn k_strata_kernel_bulk_advance_ff96885e_u_l_0(mut a0: Tstrata_types_DeltaOp) -> u8 {
let mut r_16: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
r_16 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
r_16 = 1u8;
}
_ => {
r_16 = 0u8;
}
}
}
return r_16;
}

pub fn k_strata_kernel_bulk_batch_needs_dc04af91(mut a0: Tstd_Option_7beab53f) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Intent>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_bulk_batch_needs_dc04af91_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_bulk_batch_needs_dc04af91_l_0(mut cp_9: Tstd_Option_7beab53f, mut a0: Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Tstd_Set_434a496e;
let mut t_2: Tstd_Set_434a496e;
let mut t_4: u64;
let mut t_5: u64;
t_1 = k_std_set_empty_e303dcfe();
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.bulk.batch_needs");
let mut t_3: Tstrata_types_Intent;
let mut t_7: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_11: Tstd_Set_434a496e;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_transition_needs_dd0853ce_u(cp_9.clone(), t_3);
t_11 = k_std_set_of_array_e6506419_u(t_8, t_10);
t_2 = k_std_set_union_14dbc0a2_u(t_7, t_2, t_11);
t_4 = (t_4).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_2);
}

pub fn k_strata_kernel_bulk_batch_needs_dc04af91_u(mut a0: Tstd_Option_7beab53f, mut a1: Arc<Vec<Tstrata_types_Intent>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Set_434a496e;
let mut t_1: Tstd_Set_434a496e;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_set_empty_e303dcfe();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.bulk.batch_needs");
let mut t_2: Tstrata_types_Intent;
let mut t_6: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_9: Tstd_Set_434a496e;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_transition_needs_dd0853ce_u(a0.clone(), t_2);
t_9 = k_std_set_of_array_e6506419_u(t_7, t_8);
t_1 = k_std_set_union_14dbc0a2_u(t_6, t_1, t_9);
t_3 = (t_3).wrapping_add(1u64);
}
return k_std_set_elements_51b64cf8(t_1);
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078(mut a0: Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Intent>>| -> Tstrata_types_Result_bf6b37d9 { k_strata_kernel_bulk_check_batch_d92dc078_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_bf6b37d9>) };
}

fn k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa() -> Tstrata_types_Result_bf6b37d9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa, k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa__nm_init)) }

pub fn k_strata_kernel_bulk_check_batch_d92dc078_l_0(mut cp_1: Tstrata_kernel_bulk_BatchSpec, mut a0: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_bf6b37d9 {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Arc<Vec<Big>>;
let mut t_5: Tstd_Option_fe180200;
let mut t_6: Tstd_Option_fe180200;
let mut t_8: u64;
let mut t_9: u64;
let mut x_20: Tstd_Option_fe180200;
let mut t_21: Big;
let mut t_22: u32;
let mut t_23: u8;
let mut t_24: u32;
let mut t_25: u8;
let mut t_26: u8;
let mut r_62: Tstrata_types_Result_bf6b37d9;
t_2 = Big::S(0i64);
t_3 = __nm_bofu((((a0.len() as u64)) as u128));
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = __nm_c9f673f5a2a69a1cd();
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.bulk.check_batch");
let mut t_7: Big;
let mut r_19: Tstd_Option_fe180200;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
{ let __nm_s = t_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_11: Big;
let mut t_12: Tstrata_types_Intent;
let mut t_13: Tstd_Option_e247e6e2;
let mut r_15: u8;
let mut t_16: u8;
let mut r_17: Tstd_Option_fe180200;
t_11 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_7.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.check_batch", &*{"array: out of bounds"});
} else {
}
t_12 = a0[__nm_ix(((__nm_btos(t_7.clone())) as u64))].clone();
t_13 = k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u(cp_1.f_0.clone(), t_12);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_14: Tstrata_types_ObjectTypeId;
v_14 = __f0;
r_15 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_14, cp_1.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
t_16 = ((r_15) ^ (1u8));
if (t_16) != 0 {
r_17 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_7)) };
} else {
r_17 = __nm_c9f673f5a2a69a1cd();
}
r_19 = r_17;
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
r_19 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_19;
t_8 = (t_8).wrapping_add(1u64);
}
x_20 = t_6;
t_21 = Big::S(0i64);
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_21.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.check_batch", &*{"u32 out of range"});
} else {
}
t_22 = ((__nm_btos(t_21)) as u32);
t_23 = (((cp_1.f_2.clone()) == (t_22)) as u8);
t_24 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_25 = (((cp_1.f_2.clone()) > (t_24)) as u8);
t_26 = ((t_23) | (t_25));
if (t_26) != 0 {
let mut t_27: Tstrata_types_ErrorKind;
let mut t_28: u32;
let mut t_29: Big;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Big;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Tstrata_types_DomainError;
t_27 = __nm_cfa2c4bd5bbabe6f5();
t_28 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_29 = __nm_bofu(((t_28) as u128));
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(__nm_td9b1f2eecb942a99(), &*{t_30});
t_32 = __nm_cat(t_31, &*{" changes, not "});
t_33 = __nm_bofu(((cp_1.f_2) as u128));
t_34 = __nm_bdec(t_33);
t_35 = __nm_cat(t_32, &*{t_34});
t_36 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_27, __nm_t10dd4a684f463373(), t_35);
r_62 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_36)) };
} else {
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: u8;
let mut r_61: Tstrata_types_Result_bf6b37d9;
t_37 = __nm_bofu(((cp_1.f_2.clone()) as u128));
t_38 = __nm_bofu((((a0.len() as u64)) as u128));
t_39 = __nm_blt(t_37, t_38);
if (t_39) != 0 {
let mut t_40: Tstrata_types_ErrorKind;
let mut t_41: Big;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Big;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Tstrata_types_DomainError;
t_40 = __nm_cfa2c4bd5bbabe6f5();
t_41 = __nm_bofu(((({a0}.len() as u64)) as u128));
t_42 = __nm_bdec(t_41);
t_43 = __nm_cat(__nm_tc9cb1ff0f4941062(), &*{t_42});
t_44 = __nm_cat(t_43, &*{" changes, more than the job's bound of "});
t_45 = __nm_bofu(((cp_1.f_2) as u128));
t_46 = __nm_bdec(t_45);
t_47 = __nm_cat(t_44, &*{t_46});
t_48 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_40, __nm_t10dd4a684f463373(), t_47);
r_61 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_48)) };
} else {
let mut r_60: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_60 = k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_49: Big;
let mut t_50: Tstrata_types_ErrorKind;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Tstrata_types_DomainError;
v_49 = __f0;
t_50 = __nm_cbc40585e8246c5b5();
t_51 = __nm_bdec(v_49);
t_52 = __nm_cat(__nm_t8b959aefb7c6db63(), &*{t_51});
t_53 = __nm_cat(t_52, &*{" of the batch is not a "});
t_54 = k_strata_kernel_bulk_BulkKind_name_e60d307d(cp_1.f_0);
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = __nm_cat(t_55, &*{" of "});
t_57 = cp_1.f_1.f_0;
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_50, __nm_t465cd625eec12297(), t_58);
r_60 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_59)) };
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
return r_62;
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u(mut a0: Tstrata_kernel_bulk_BatchSpec, mut a1: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: Arc<Vec<Big>>;
let mut t_3: Tstd_Option_fe180200;
let mut t_4: Tstd_Option_fe180200;
let mut t_6: u64;
let mut t_7: u64;
let mut x_18: Tstd_Option_fe180200;
let mut t_19: Big;
let mut t_20: u32;
let mut t_21: u8;
let mut t_22: u32;
let mut t_23: u8;
let mut t_24: u8;
let mut r_60: Tstrata_types_Result_bf6b37d9;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = __nm_c9f673f5a2a69a1cd();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.bulk.check_batch");
let mut t_5: Big;
let mut r_17: Tstd_Option_fe180200;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_9: Big;
let mut t_10: Tstrata_types_Intent;
let mut t_11: Tstd_Option_e247e6e2;
let mut r_13: u8;
let mut t_14: u8;
let mut r_15: Tstd_Option_fe180200;
t_9 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_9, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.check_batch", &*{"array: out of bounds"});
} else {
}
t_10 = a1[__nm_ix(((__nm_btos(t_5.clone())) as u64))].clone();
t_11 = k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u(a0.f_0.clone(), t_10);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_13 = 0u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_12: Tstrata_types_ObjectTypeId;
v_12 = __f0;
r_13 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_12, a0.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
t_14 = ((r_13) ^ (1u8));
if (t_14) != 0 {
r_15 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_5)) };
} else {
r_15 = __nm_c9f673f5a2a69a1cd();
}
r_17 = r_15;
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
r_17 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_17;
t_6 = (t_6).wrapping_add(1u64);
}
x_18 = t_4;
t_19 = Big::S(0i64);
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_19.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.check_batch", &*{"u32 out of range"});
} else {
}
t_20 = ((__nm_btos(t_19)) as u32);
t_21 = (((a0.f_2.clone()) == (t_20)) as u8);
t_22 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_23 = (((a0.f_2.clone()) > (t_22)) as u8);
t_24 = ((t_21) | (t_23));
if (t_24) != 0 {
let mut t_25: Tstrata_types_ErrorKind;
let mut t_26: u32;
let mut t_27: Big;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Big;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Tstrata_types_DomainError;
t_25 = __nm_cfa2c4bd5bbabe6f5();
t_26 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_27 = __nm_bofu(((t_26) as u128));
t_28 = __nm_bdec(t_27);
t_29 = __nm_cat(__nm_td9b1f2eecb942a99(), &*{t_28});
t_30 = __nm_cat(t_29, &*{" changes, not "});
t_31 = __nm_bofu(((a0.f_2) as u128));
t_32 = __nm_bdec(t_31);
t_33 = __nm_cat(t_30, &*{t_32});
t_34 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_25, __nm_t10dd4a684f463373(), t_33);
r_60 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_34)) };
} else {
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: u8;
let mut r_59: Tstrata_types_Result_bf6b37d9;
t_35 = __nm_bofu(((a0.f_2.clone()) as u128));
t_36 = __nm_bofu((((a1.len() as u64)) as u128));
t_37 = __nm_blt(t_35, t_36);
if (t_37) != 0 {
let mut t_38: Tstrata_types_ErrorKind;
let mut t_39: Big;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Big;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Tstrata_types_DomainError;
t_38 = __nm_cfa2c4bd5bbabe6f5();
t_39 = __nm_bofu(((({a1}.len() as u64)) as u128));
t_40 = __nm_bdec(t_39);
t_41 = __nm_cat(__nm_tc9cb1ff0f4941062(), &*{t_40});
t_42 = __nm_cat(t_41, &*{" changes, more than the job's bound of "});
t_43 = __nm_bofu(((a0.f_2) as u128));
t_44 = __nm_bdec(t_43);
t_45 = __nm_cat(t_42, &*{t_44});
t_46 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_38, __nm_t10dd4a684f463373(), t_45);
r_59 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_46)) };
} else {
let mut r_58: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = x_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_58 = k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_47: Big;
let mut t_48: Tstrata_types_ErrorKind;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Tstrata_types_DomainError;
v_47 = __f0;
t_48 = __nm_cbc40585e8246c5b5();
t_49 = __nm_bdec(v_47);
t_50 = __nm_cat(__nm_t8b959aefb7c6db63(), &*{t_49});
t_51 = __nm_cat(t_50, &*{" of the batch is not a "});
t_52 = k_strata_kernel_bulk_BulkKind_name_e60d307d(a0.f_0);
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = __nm_cat(t_53, &*{" of "});
t_55 = a0.f_1.f_0;
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_48, __nm_t465cd625eec12297(), t_56);
r_58 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_57)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
r_60 = r_59;
}
return r_60;
}

fn k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361() -> Tstrata_types_Result_bf6b37d9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361, k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361__nm_init)) }

pub fn k_strata_kernel_bulk_decide_batch_3c887d13(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>> { k_strata_kernel_bulk_decide_batch_3c887d13_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>>>) };
}

fn k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e__nm_init() -> Arc<Vec<Tstrata_types_TransitionResult>> {
return Arc::new(Vec::<Tstrata_types_TransitionResult>::new());
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e() -> Arc<Vec<Tstrata_types_TransitionResult>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e, k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e__nm_init)) }

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_l_0(mut cp_57: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>> {
return { let __c0 = cp_57; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_bulk_BatchSpec| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0> { k_strata_kernel_bulk_decide_batch_3c887d13_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>>) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_l_1(mut cp_55: Tstrata_types_State, mut cp_56: Tstrata_types_Context, mut a0: Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0> {
return { let __c0 = a0; let __c1 = cp_55; let __c2 = cp_56; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Intent>>| -> Tstrata_types_Result_fc8d3ee0 { k_strata_kernel_bulk_decide_batch_3c887d13_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_l_2(mut cp_3: Tstrata_kernel_bulk_BatchSpec, mut cp_9: Tstrata_types_State, mut cp_21: Tstrata_types_Context, mut a0: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0 {
let mut t_4: Tstrata_types_Result_bf6b37d9;
let mut r_54: Tstrata_types_Result_fc8d3ee0;
t_4 = k_strata_kernel_bulk_check_batch_d92dc078_u(cp_3, a0.clone());
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Arc<Vec<Big>>;
let mut t_10: Arc<Vec<Tstrata_types_TransitionResult>>;
let mut t_11: Tstd_Tuple2_09a90051;
let mut t_12: Tstrata_types_Result_29c0e324;
let mut t_13: Tstrata_types_Result_29c0e324;
let mut t_15: u64;
let mut t_16: u64;
let mut r_52: Tstrata_types_Result_fc8d3ee0;
t_6 = Big::S(0i64);
t_7 = __nm_bofu((((a0.len() as u64)) as u128));
t_8 = k_std_array_range_b5e8a0dd_u(t_6, t_7);
t_10 = k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e();
t_11 = Tstd_Tuple2_09a90051 { f_0: cp_9, f_1: t_10 };
t_12 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_11)) };
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_8.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.bulk.decide_batch");
let mut t_14: Big;
let mut r_49: Tstrata_types_Result_29c0e324;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_8[__nm_ix(t_15)].clone();
{ let __nm_s = t_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
let mut v_18: Tstd_Tuple2_09a90051;
let mut t_19: Big;
let mut t_20: Tstrata_types_Intent;
let mut t_22: Tstrata_types_Result_738e0f60;
let mut r_47: Tstrata_types_Result_29c0e324;
v_18 = __f0.clone();
t_19 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_14.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.decide_batch", &*{"array: out of bounds"});
} else {
}
t_20 = a0[__nm_ix(((__nm_btos(t_14.clone())) as u64))].clone();
t_22 = k_strata_kernel_transition_transition_3bc2a4c6_u(v_18.f_0.clone(), t_20, cp_21.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_23: Tstrata_types_TransitionResult;
let mut t_24: Tstd_Option_6085bea9;
let mut r_38: Tstrata_types_Result_29c0e324;
v_23 = __f0;
t_24 = v_18.f_0.f_1.clone();
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_25: Tstrata_types_ErrorKind;
let mut t_26: Tstrata_types_DomainError;
t_25 = __nm_cf0c71234f1891674();
t_26 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, __nm_tebcf8c385160be66());
r_38 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(t_26)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_27: Tstrata_types_TenantState;
let mut t_28: Tstd_Tuple2_2e382d75;
let mut r_37: Tstrata_types_Result_29c0e324;
v_27 = __f0;
t_28 = k_strata_kernel_bulk_advance_ff96885e_u(v_27, v_23.clone());
{ let __nm_s = t_28.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_30: Tstrata_types_TenantId;
let mut t_31: Tstd_Option_6085bea9;
let mut t_32: Tstrata_types_Coverage;
let mut t_33: Tstrata_types_State;
let mut t_34: Arc<Vec<Tstrata_types_TransitionResult>>;
let mut t_35: Tstd_Tuple2_09a90051;
t_30 = v_18.f_0.f_0.clone();
t_31 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_28.f_1)) };
t_32 = v_18.f_0.f_2;
t_33 = Tstrata_types_State { f_0: t_30, f_1: t_31, f_2: t_32 };
t_34 = { let mut __t = v_18.f_1; let __v = v_23; __nm_push("strata.kernel.bulk.decide_batch", &mut __t, __v); __t };
t_35 = Tstd_Tuple2_09a90051 { f_0: t_33, f_1: t_34 };
r_37 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_35)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_36: Tstrata_types_DomainError;
v_36 = __f0;
r_37 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
r_47 = r_38;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_39: Tstrata_types_DomainError;
let mut t_40: Tstrata_types_ErrorKind;
let mut t_41: u8;
let mut r_46: Tstrata_types_DomainError;
v_39 = __f0;
t_40 = __nm_c565af3e4c61071da();
t_41 = k_strata_types_ErrorKind_eq_2f326402_u(v_39.f_0.clone(), t_40);
if (t_41) != 0 {
r_46 = v_39;
} else {
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_42 = __nm_bdec(t_14);
t_43 = __nm_cat(__nm_t8b959aefb7c6db63(), &*{t_42});
t_44 = __nm_cat(t_43, &*{" of the batch: "});
t_45 = __nm_cat(t_44, &*{v_39.f_1});
r_46 = Tstrata_types_DomainError { f_0: v_39.f_0, f_1: t_45, f_2: v_39.f_2, f_3: v_39.f_3 };
}
r_47 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(r_46)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
r_49 = t_13;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_49;
t_15 = (t_15).wrapping_add(1u64);
}
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
let mut v_50: Tstd_Tuple2_09a90051;
v_50 = __f0;
r_52 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C0(v_50.f_1)) };
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
let mut v_51: Tstrata_types_DomainError;
v_51 = __f0;
r_52 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_53: Tstrata_types_DomainError;
v_53 = __f0;
r_54 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
return r_54;
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context, mut a2: Tstrata_kernel_bulk_BatchSpec, mut a3: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0 {
let mut t_0: Tstrata_types_Result_bf6b37d9;
let mut r_48: Tstrata_types_Result_fc8d3ee0;
t_0 = k_strata_kernel_bulk_check_batch_d92dc078_u(a2, a3.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Arc<Vec<Big>>;
let mut t_5: Arc<Vec<Tstrata_types_TransitionResult>>;
let mut t_6: Tstd_Tuple2_09a90051;
let mut t_7: Tstrata_types_Result_29c0e324;
let mut t_8: Tstrata_types_Result_29c0e324;
let mut t_10: u64;
let mut t_11: u64;
let mut r_46: Tstrata_types_Result_fc8d3ee0;
t_2 = Big::S(0i64);
t_3 = __nm_bofu((((a3.len() as u64)) as u128));
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a();
t_6 = Tstd_Tuple2_09a90051 { f_0: a0, f_1: t_5 };
t_7 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_6)) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_4.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.bulk.decide_batch");
let mut t_9: Big;
let mut r_43: Tstrata_types_Result_29c0e324;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_4[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
let mut v_13: Tstd_Tuple2_09a90051;
let mut t_14: Big;
let mut t_15: Tstrata_types_Intent;
let mut t_16: Tstrata_types_Result_738e0f60;
let mut r_41: Tstrata_types_Result_29c0e324;
v_13 = __f0.clone();
t_14 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_9.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.decide_batch", &*{"array: out of bounds"});
} else {
}
t_15 = a3[__nm_ix(((__nm_btos(t_9.clone())) as u64))].clone();
t_16 = k_strata_kernel_transition_transition_3bc2a4c6_u(v_13.f_0.clone(), t_15, a1.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_17: Tstrata_types_TransitionResult;
let mut t_18: Tstd_Option_6085bea9;
let mut r_32: Tstrata_types_Result_29c0e324;
v_17 = __f0;
t_18 = v_13.f_0.f_1.clone();
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_19: Tstrata_types_ErrorKind;
let mut t_20: Tstrata_types_DomainError;
t_19 = __nm_cf0c71234f1891674();
t_20 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, __nm_tebcf8c385160be66());
r_32 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(t_20)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_21: Tstrata_types_TenantState;
let mut t_22: Tstd_Tuple2_2e382d75;
let mut r_31: Tstrata_types_Result_29c0e324;
v_21 = __f0;
t_22 = k_strata_kernel_bulk_advance_ff96885e_u(v_21, v_17.clone());
{ let __nm_s = t_22.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_24: Tstrata_types_TenantId;
let mut t_25: Tstd_Option_6085bea9;
let mut t_26: Tstrata_types_Coverage;
let mut t_27: Tstrata_types_State;
let mut t_28: Arc<Vec<Tstrata_types_TransitionResult>>;
let mut t_29: Tstd_Tuple2_09a90051;
t_24 = v_13.f_0.f_0.clone();
t_25 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_22.f_1)) };
t_26 = v_13.f_0.f_2;
t_27 = Tstrata_types_State { f_0: t_24, f_1: t_25, f_2: t_26 };
t_28 = { let mut __t = v_13.f_1; let __v = v_17; __nm_push("strata.kernel.bulk.decide_batch", &mut __t, __v); __t };
t_29 = Tstd_Tuple2_09a90051 { f_0: t_27, f_1: t_28 };
r_31 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_29)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_30: Tstrata_types_DomainError;
v_30 = __f0;
r_31 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(v_30)) };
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
r_41 = r_32;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_33: Tstrata_types_DomainError;
let mut t_34: Tstrata_types_ErrorKind;
let mut t_35: u8;
let mut r_40: Tstrata_types_DomainError;
v_33 = __f0;
t_34 = __nm_c565af3e4c61071da();
t_35 = k_strata_types_ErrorKind_eq_2f326402_u(v_33.f_0.clone(), t_34);
if (t_35) != 0 {
r_40 = v_33;
} else {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
t_36 = __nm_bdec(t_9);
t_37 = __nm_cat(__nm_t8b959aefb7c6db63(), &*{t_36});
t_38 = __nm_cat(t_37, &*{" of the batch: "});
t_39 = __nm_cat(t_38, &*{v_33.f_1});
r_40 = Tstrata_types_DomainError { f_0: v_33.f_0, f_1: t_39, f_2: v_33.f_2, f_3: v_33.f_3 };
}
r_41 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(r_40)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
r_43 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_43;
t_10 = (t_10).wrapping_add(1u64);
}
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
let mut v_44: Tstd_Tuple2_09a90051;
v_44 = __f0;
r_46 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C0(v_44.f_1)) };
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
let mut v_45: Tstrata_types_DomainError;
v_45 = __f0;
r_46 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_47: Tstrata_types_DomainError;
v_47 = __f0;
r_48 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

fn k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a__nm_init() -> Arc<Vec<Tstrata_types_TransitionResult>> {
return Arc::new(Vec::<Tstrata_types_TransitionResult>::new());
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a() -> Arc<Vec<Tstrata_types_TransitionResult>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a, k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a__nm_init)) }

pub fn k_strata_kernel_bulk_refuse_d6f234a5_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<String>, mut a2: Arc<String>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9();
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.bulk.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

fn k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9, k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9__nm_init)) }

struct __nm_Ks {
__nm_c560e07706b0af821: std::cell::RefCell<Option<Tstrata_kernel_bulk_BulkKind>>,
__nm_c565af3e4c61071da: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c6a9e8e51cbb18f01: std::cell::RefCell<Option<Tstd_Option_e247e6e2>>,
__nm_c9f673f5a2a69a1cd: std::cell::RefCell<Option<Tstd_Option_fe180200>>,
__nm_cbc40585e8246c5b5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cf0c71234f1891674: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cfa2c4bd5bbabe6f5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_t01746a8fe66e4179: std::cell::RefCell<Option<Arc<String>>>,
__nm_t10dd4a684f463373: std::cell::RefCell<Option<Arc<String>>>,
__nm_t23d7db25b985c33e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t465cd625eec12297: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8b959aefb7c6db63: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc12133b4738341a: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc9cb1ff0f4941062: std::cell::RefCell<Option<Arc<String>>>,
__nm_td9b1f2eecb942a99: std::cell::RefCell<Option<Arc<String>>>,
__nm_tebcf8c385160be66: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8: std::cell::RefCell<Option<Tstrata_types_Result_bf6b37d9>>,
k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa: std::cell::RefCell<Option<Tstrata_types_Result_bf6b37d9>>,
k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361: std::cell::RefCell<Option<Tstrata_types_Result_bf6b37d9>>,
k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_TransitionResult>>>>,
k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_TransitionResult>>>>,
k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c560e07706b0af821: std::cell::RefCell::new(None), __nm_c565af3e4c61071da: std::cell::RefCell::new(None), __nm_c6a9e8e51cbb18f01: std::cell::RefCell::new(None), __nm_c9f673f5a2a69a1cd: std::cell::RefCell::new(None), __nm_cbc40585e8246c5b5: std::cell::RefCell::new(None), __nm_cf0c71234f1891674: std::cell::RefCell::new(None), __nm_cfa2c4bd5bbabe6f5: std::cell::RefCell::new(None), __nm_t01746a8fe66e4179: std::cell::RefCell::new(None), __nm_t10dd4a684f463373: std::cell::RefCell::new(None), __nm_t23d7db25b985c33e: std::cell::RefCell::new(None), __nm_t465cd625eec12297: std::cell::RefCell::new(None), __nm_t8b959aefb7c6db63: std::cell::RefCell::new(None), __nm_tbc12133b4738341a: std::cell::RefCell::new(None), __nm_tc9cb1ff0f4941062: std::cell::RefCell::new(None), __nm_td9b1f2eecb942a99: std::cell::RefCell::new(None), __nm_tebcf8c385160be66: std::cell::RefCell::new(None), k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8: std::cell::RefCell::new(None), k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa: std::cell::RefCell::new(None), k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361: std::cell::RefCell::new(None), k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e: std::cell::RefCell::new(None), k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a: std::cell::RefCell::new(None), k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c560e07706b0af821() -> Tstrata_kernel_bulk_BulkKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c560e07706b0af821, || Tstrata_kernel_bulk_BulkKind { v: Arc::new(__nm_Tstrata_kernel_bulk_BulkKind::C0) })) }
#[inline]
fn __nm_c565af3e4c61071da() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c565af3e4c61071da, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) })) }
#[inline]
fn __nm_c6a9e8e51cbb18f01() -> Tstd_Option_e247e6e2 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6a9e8e51cbb18f01, || Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) })) }
#[inline]
fn __nm_c9f673f5a2a69a1cd() -> Tstd_Option_fe180200 { __NM_KS.with(|k| __nm_kget(&k.__nm_c9f673f5a2a69a1cd, || Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) })) }
#[inline]
fn __nm_cbc40585e8246c5b5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cbc40585e8246c5b5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) })) }
#[inline]
fn __nm_cf0c71234f1891674() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cf0c71234f1891674, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) })) }
#[inline]
fn __nm_cfa2c4bd5bbabe6f5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfa2c4bd5bbabe6f5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) })) }
#[inline]
fn __nm_t01746a8fe66e4179() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t01746a8fe66e4179, || Arc::new(String::from("update")))) }
#[inline]
fn __nm_t10dd4a684f463373() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t10dd4a684f463373, || Arc::new(String::from("bulk:batch_bound")))) }
#[inline]
fn __nm_t23d7db25b985c33e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t23d7db25b985c33e, || Arc::new(String::from("load")))) }
#[inline]
fn __nm_t465cd625eec12297() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t465cd625eec12297, || Arc::new(String::from("bulk:batch_item")))) }
#[inline]
fn __nm_t8b959aefb7c6db63() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8b959aefb7c6db63, || Arc::new(String::from("change ")))) }
#[inline]
fn __nm_tbc12133b4738341a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc12133b4738341a, || Arc::new(String::from("delete")))) }
#[inline]
fn __nm_tc9cb1ff0f4941062() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc9cb1ff0f4941062, || Arc::new(String::from("the batch carries ")))) }
#[inline]
fn __nm_td9b1f2eecb942a99() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td9b1f2eecb942a99, || Arc::new(String::from("a bulk job declares a batch bound of 1 to ")))) }
#[inline]
fn __nm_tebcf8c385160be66() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tebcf8c385160be66, || Arc::new(String::from("a bulk job runs on an existing tenant")))) }

