#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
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
use nmk_strata_kernel_agents_cyc_6::*;
use nmk_strata_kernel_agents_cyc_7::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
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
pub fn __nm_zero() -> Self { Tstrata_kernel_bulk_BulkKind { v: Arc::new(__nm_Tstrata_kernel_bulk_BulkKind::C0) } }
}

pub fn k_strata_kernel_bulk_BulkKind_name_e60d307d(mut a0: Tstrata_kernel_bulk_BulkKind) -> Arc<String> {
let mut r_0: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_bulk_BulkKind::C0 => {
r_0 = k_strata_kernel_bulk_BulkKind_name_e60d307d_k24d98fdd();
}
__nm_Tstrata_kernel_bulk_BulkKind::C1 => {
r_0 = k_strata_kernel_bulk_BulkKind_name_e60d307d_k95a937ba();
}
__nm_Tstrata_kernel_bulk_BulkKind::C2 => {
r_0 = k_strata_kernel_bulk_BulkKind_name_e60d307d_kd2ecd030();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_kernel_bulk_BulkKind_name_e60d307d_k24d98fdd__nm_init() -> Arc<String> {
return Arc::new(String::from("load"));
}

pub fn k_strata_kernel_bulk_BulkKind_name_e60d307d_k24d98fdd() -> Arc<String> { __nm_konst(10823343941225127650u64, "k_strata_kernel_bulk_BulkKind_name_e60d307d_k24d98fdd", k_strata_kernel_bulk_BulkKind_name_e60d307d_k24d98fdd__nm_init) }

fn k_strata_kernel_bulk_BulkKind_name_e60d307d_k95a937ba__nm_init() -> Arc<String> {
return Arc::new(String::from("update"));
}

pub fn k_strata_kernel_bulk_BulkKind_name_e60d307d_k95a937ba() -> Arc<String> { __nm_konst(14896935074641024365u64, "k_strata_kernel_bulk_BulkKind_name_e60d307d_k95a937ba", k_strata_kernel_bulk_BulkKind_name_e60d307d_k95a937ba__nm_init) }

fn k_strata_kernel_bulk_BulkKind_name_e60d307d_kd2ecd030__nm_init() -> Arc<String> {
return Arc::new(String::from("delete"));
}

pub fn k_strata_kernel_bulk_BulkKind_name_e60d307d_kd2ecd030() -> Arc<String> { __nm_konst(14618620320979104814u64, "k_strata_kernel_bulk_BulkKind_name_e60d307d_kd2ecd030", k_strata_kernel_bulk_BulkKind_name_e60d307d_kd2ecd030__nm_init) }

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
r_68 = k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u_kd0105ca8();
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
r_137 = k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u_kd0105ca8();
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
r_206 = k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u_kd0105ca8();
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

fn k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u_kd0105ca8__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u_kd0105ca8() -> Tstd_Option_e247e6e2 { __nm_konst(11284383603170933037u64, "k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u_kd0105ca8", k_strata_kernel_bulk_BulkKind_object_of_591c4b3e_u_kd0105ca8__nm_init) }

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

pub fn k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(7972729614709467392u64, "k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8", k_strata_kernel_bulk_advance_ff96885e_u_kd22991a8__nm_init) }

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

fn k_strata_kernel_bulk_check_batch_d92dc078_k0e115a8c__nm_init() -> Arc<String> {
return Arc::new(String::from("the batch carries "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_k0e115a8c() -> Arc<String> { __nm_konst(15729749448468102080u64, "k_strata_kernel_bulk_check_batch_d92dc078_k0e115a8c", k_strata_kernel_bulk_check_batch_d92dc078_k0e115a8c__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_k1a775090__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_k1a775090() -> Arc<String> { __nm_konst(863207550115261240u64, "k_strata_kernel_bulk_check_batch_d92dc078_k1a775090", k_strata_kernel_bulk_check_batch_d92dc078_k1a775090__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_k26604bf0__nm_init() -> Arc<String> {
return Arc::new(String::from(" changes, more than the job's bound of "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_k26604bf0() -> Arc<String> { __nm_konst(5948116046431328690u64, "k_strata_kernel_bulk_check_batch_d92dc078_k26604bf0", k_strata_kernel_bulk_check_batch_d92dc078_k26604bf0__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_k69c29081__nm_init() -> Tstd_Option_fe180200 {
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_k69c29081() -> Tstd_Option_fe180200 { __nm_konst(9546386211874039583u64, "k_strata_kernel_bulk_check_batch_d92dc078_k69c29081", k_strata_kernel_bulk_check_batch_d92dc078_k69c29081__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_k6ec3a579__nm_init() -> Arc<String> {
return Arc::new(String::from("change "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_k6ec3a579() -> Arc<String> { __nm_konst(7088950126612284881u64, "k_strata_kernel_bulk_check_batch_d92dc078_k6ec3a579", k_strata_kernel_bulk_check_batch_d92dc078_k6ec3a579__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_k986468e6__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_k986468e6() -> Tstrata_types_ErrorKind { __nm_konst(9415061202232671500u64, "k_strata_kernel_bulk_check_batch_d92dc078_k986468e6", k_strata_kernel_bulk_check_batch_d92dc078_k986468e6__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_ka2f9935d__nm_init() -> Arc<String> {
return Arc::new(String::from(" of the batch is not a "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_ka2f9935d() -> Arc<String> { __nm_konst(7478787118809209695u64, "k_strata_kernel_bulk_check_batch_d92dc078_ka2f9935d", k_strata_kernel_bulk_check_batch_d92dc078_ka2f9935d__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_ka43e26cb__nm_init() -> Arc<String> {
return Arc::new(String::from("a bulk job declares a batch bound of 1 to "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_ka43e26cb() -> Arc<String> { __nm_konst(9036509144910480924u64, "k_strata_kernel_bulk_check_batch_d92dc078_ka43e26cb", k_strata_kernel_bulk_check_batch_d92dc078_ka43e26cb__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_kbb42f99a__nm_init() -> Arc<String> {
return Arc::new(String::from("bulk:batch_item"));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_kbb42f99a() -> Arc<String> { __nm_konst(2345107212733827256u64, "k_strata_kernel_bulk_check_batch_d92dc078_kbb42f99a", k_strata_kernel_bulk_check_batch_d92dc078_kbb42f99a__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_kdc5b3c97__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_kdc5b3c97() -> Tstrata_types_ErrorKind { __nm_konst(11243854953468180077u64, "k_strata_kernel_bulk_check_batch_d92dc078_kdc5b3c97", k_strata_kernel_bulk_check_batch_d92dc078_kdc5b3c97__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_ke71a630e__nm_init() -> Arc<String> {
return Arc::new(String::from(" changes, not "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_ke71a630e() -> Arc<String> { __nm_konst(1049178803563214461u64, "k_strata_kernel_bulk_check_batch_d92dc078_ke71a630e", k_strata_kernel_bulk_check_batch_d92dc078_ke71a630e__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(16556692581778409217u64, "k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa", k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_kf5965c8e__nm_init() -> Arc<String> {
return Arc::new(String::from("bulk:batch_bound"));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_kf5965c8e() -> Arc<String> { __nm_konst(5096423117090261227u64, "k_strata_kernel_bulk_check_batch_d92dc078_kf5965c8e", k_strata_kernel_bulk_check_batch_d92dc078_kf5965c8e__nm_init) }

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
let mut r_72: Tstrata_types_Result_bf6b37d9;
t_2 = Big::S(0i64);
t_3 = __nm_bofu((((a0.len() as u64)) as u128));
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = k_strata_kernel_bulk_check_batch_d92dc078_k69c29081();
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
__nm_fail("strata.kernel.bulk.check_batch", &*{Arc::new(String::from("array: out of bounds"))});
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
r_17 = k_strata_kernel_bulk_check_batch_d92dc078_k69c29081();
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
__nm_fail("strata.kernel.bulk.check_batch", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_22 = ((__nm_btos(t_21)) as u32);
t_23 = (((cp_1.f_2.clone()) == (t_22)) as u8);
t_24 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_25 = (((cp_1.f_2.clone()) > (t_24)) as u8);
t_26 = ((t_23) | (t_25));
if (t_26) != 0 {
let mut t_27: Tstrata_types_ErrorKind;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: u32;
let mut t_31: Big;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Big;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_DomainError;
t_27 = k_strata_kernel_bulk_check_batch_d92dc078_k986468e6();
t_28 = k_strata_kernel_bulk_check_batch_d92dc078_kf5965c8e();
t_29 = k_strata_kernel_bulk_check_batch_d92dc078_ka43e26cb();
t_30 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_31 = __nm_bofu(((t_30) as u128));
t_32 = __nm_bdec(t_31);
t_33 = __nm_cat(t_29, &*{t_32});
t_34 = k_strata_kernel_bulk_check_batch_d92dc078_ke71a630e();
t_35 = __nm_cat(t_33, &*{t_34});
t_36 = __nm_bofu(((cp_1.f_2) as u128));
t_37 = __nm_bdec(t_36);
t_38 = __nm_cat(t_35, &*{t_37});
t_39 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_27, t_28, t_38);
r_72 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_39)) };
} else {
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: u8;
let mut r_71: Tstrata_types_Result_bf6b37d9;
t_40 = __nm_bofu(((cp_1.f_2.clone()) as u128));
t_41 = __nm_bofu((((a0.len() as u64)) as u128));
t_42 = __nm_blt(t_40, t_41);
if (t_42) != 0 {
let mut t_43: Tstrata_types_ErrorKind;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Big;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Big;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Tstrata_types_DomainError;
t_43 = k_strata_kernel_bulk_check_batch_d92dc078_k986468e6();
t_44 = k_strata_kernel_bulk_check_batch_d92dc078_kf5965c8e();
t_45 = k_strata_kernel_bulk_check_batch_d92dc078_k0e115a8c();
t_46 = __nm_bofu(((({a0}.len() as u64)) as u128));
t_47 = __nm_bdec(t_46);
t_48 = __nm_cat(t_45, &*{t_47});
t_49 = k_strata_kernel_bulk_check_batch_d92dc078_k26604bf0();
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = __nm_bofu(((cp_1.f_2) as u128));
t_52 = __nm_bdec(t_51);
t_53 = __nm_cat(t_50, &*{t_52});
t_54 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_43, t_44, t_53);
r_71 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_54)) };
} else {
let mut r_70: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_70 = k_strata_kernel_bulk_check_batch_d92dc078_kf40250aa();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_55: Big;
let mut t_56: Tstrata_types_ErrorKind;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Tstrata_types_DomainError;
v_55 = __f0;
t_56 = k_strata_kernel_bulk_check_batch_d92dc078_kdc5b3c97();
t_57 = k_strata_kernel_bulk_check_batch_d92dc078_kbb42f99a();
t_58 = k_strata_kernel_bulk_check_batch_d92dc078_k6ec3a579();
t_59 = __nm_bdec(v_55);
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = k_strata_kernel_bulk_check_batch_d92dc078_ka2f9935d();
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_bulk_BulkKind_name_e60d307d(cp_1.f_0);
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = k_strata_kernel_bulk_check_batch_d92dc078_k1a775090();
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = cp_1.f_1.f_0;
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_56, t_57, t_68);
r_70 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_69)) };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
r_72 = r_71;
}
return r_72;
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
let mut r_70: Tstrata_types_Result_bf6b37d9;
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a1.len() as u64)) as u128));
t_2 = k_std_array_range_b5e8a0dd_u(t_0, t_1);
t_3 = k_strata_kernel_bulk_check_batch_d92dc078_u_kcaebb5b0();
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
__nm_fail("strata.kernel.bulk.check_batch", &*{Arc::new(String::from("array: out of bounds"))});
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
r_15 = k_strata_kernel_bulk_check_batch_d92dc078_u_kcaebb5b0();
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
__nm_fail("strata.kernel.bulk.check_batch", &*{Arc::new(String::from("u32 out of range"))});
} else {
}
t_20 = ((__nm_btos(t_19)) as u32);
t_21 = (((a0.f_2.clone()) == (t_20)) as u8);
t_22 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_23 = (((a0.f_2.clone()) > (t_22)) as u8);
t_24 = ((t_21) | (t_23));
if (t_24) != 0 {
let mut t_25: Tstrata_types_ErrorKind;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: u32;
let mut t_29: Big;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Big;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_DomainError;
t_25 = k_strata_kernel_bulk_check_batch_d92dc078_u_kcd3f0e31();
t_26 = k_strata_kernel_bulk_check_batch_d92dc078_u_kc3ce0746();
t_27 = k_strata_kernel_bulk_check_batch_d92dc078_u_k942ac793();
t_28 = k_strata_kernel_bulk_MAX_BATCH_CHANGES_633c1a16(0u8);
t_29 = __nm_bofu(((t_28) as u128));
t_30 = __nm_bdec(t_29);
t_31 = __nm_cat(t_27, &*{t_30});
t_32 = k_strata_kernel_bulk_check_batch_d92dc078_u_k2e6dbaed();
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = __nm_bofu(((a0.f_2) as u128));
t_35 = __nm_bdec(t_34);
t_36 = __nm_cat(t_33, &*{t_35});
t_37 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_25, t_26, t_36);
r_70 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_37)) };
} else {
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: u8;
let mut r_69: Tstrata_types_Result_bf6b37d9;
t_38 = __nm_bofu(((a0.f_2.clone()) as u128));
t_39 = __nm_bofu((((a1.len() as u64)) as u128));
t_40 = __nm_blt(t_38, t_39);
if (t_40) != 0 {
let mut t_41: Tstrata_types_ErrorKind;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Big;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Big;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Tstrata_types_DomainError;
t_41 = k_strata_kernel_bulk_check_batch_d92dc078_u_kcd3f0e31();
t_42 = k_strata_kernel_bulk_check_batch_d92dc078_u_kc3ce0746();
t_43 = k_strata_kernel_bulk_check_batch_d92dc078_u_k79c8ee12();
t_44 = __nm_bofu(((({a1}.len() as u64)) as u128));
t_45 = __nm_bdec(t_44);
t_46 = __nm_cat(t_43, &*{t_45});
t_47 = k_strata_kernel_bulk_check_batch_d92dc078_u_k7f82d669();
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = __nm_bofu(((a0.f_2) as u128));
t_50 = __nm_bdec(t_49);
t_51 = __nm_cat(t_48, &*{t_50});
t_52 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_41, t_42, t_51);
r_69 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_52)) };
} else {
let mut r_68: Tstrata_types_Result_bf6b37d9;
{ let __nm_s = x_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
r_68 = k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361();
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_53: Big;
let mut t_54: Tstrata_types_ErrorKind;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Tstrata_types_DomainError;
v_53 = __f0;
t_54 = k_strata_kernel_bulk_check_batch_d92dc078_u_k46baacc1();
t_55 = k_strata_kernel_bulk_check_batch_d92dc078_u_kee5a96df();
t_56 = k_strata_kernel_bulk_check_batch_d92dc078_u_ke940683c();
t_57 = __nm_bdec(v_53);
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = k_strata_kernel_bulk_check_batch_d92dc078_u_k3a3acb0a();
t_60 = __nm_cat(t_58, &*{t_59});
t_61 = k_strata_kernel_bulk_BulkKind_name_e60d307d(a0.f_0);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = k_strata_kernel_bulk_check_batch_d92dc078_u_k3d08cfd4();
t_64 = __nm_cat(t_62, &*{t_63});
t_65 = a0.f_1.f_0;
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = k_strata_kernel_bulk_refuse_d6f234a5_u(t_54, t_55, t_66);
r_68 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_67)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
r_70 = r_69;
}
return r_70;
}

fn k_strata_kernel_bulk_check_batch_d92dc078_u_k2e6dbaed__nm_init() -> Arc<String> {
return Arc::new(String::from(" changes, not "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_k2e6dbaed() -> Arc<String> { __nm_konst(5950819457906956869u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_k2e6dbaed", k_strata_kernel_bulk_check_batch_d92dc078_u_k2e6dbaed__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_k3a3acb0a__nm_init() -> Arc<String> {
return Arc::new(String::from(" of the batch is not a "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_k3a3acb0a() -> Arc<String> { __nm_konst(10766845027019507000u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_k3a3acb0a", k_strata_kernel_bulk_check_batch_d92dc078_u_k3a3acb0a__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_k3d08cfd4__nm_init() -> Arc<String> {
return Arc::new(String::from(" of "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_k3d08cfd4() -> Arc<String> { __nm_konst(11318800015089205481u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_k3d08cfd4", k_strata_kernel_bulk_check_batch_d92dc078_u_k3d08cfd4__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_k46baacc1__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_k46baacc1() -> Tstrata_types_ErrorKind { __nm_konst(12665332913100469839u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_k46baacc1", k_strata_kernel_bulk_check_batch_d92dc078_u_k46baacc1__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(5139282128664053709u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361", k_strata_kernel_bulk_check_batch_d92dc078_u_k711fc361__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_k79c8ee12__nm_init() -> Arc<String> {
return Arc::new(String::from("the batch carries "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_k79c8ee12() -> Arc<String> { __nm_konst(17892239201499495042u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_k79c8ee12", k_strata_kernel_bulk_check_batch_d92dc078_u_k79c8ee12__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_k7f82d669__nm_init() -> Arc<String> {
return Arc::new(String::from(" changes, more than the job's bound of "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_k7f82d669() -> Arc<String> { __nm_konst(15591988843242954349u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_k7f82d669", k_strata_kernel_bulk_check_batch_d92dc078_u_k7f82d669__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_k942ac793__nm_init() -> Arc<String> {
return Arc::new(String::from("a bulk job declares a batch bound of 1 to "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_k942ac793() -> Arc<String> { __nm_konst(15460742623967216000u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_k942ac793", k_strata_kernel_bulk_check_batch_d92dc078_u_k942ac793__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_kc3ce0746__nm_init() -> Arc<String> {
return Arc::new(String::from("bulk:batch_bound"));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_kc3ce0746() -> Arc<String> { __nm_konst(5001282896947842636u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_kc3ce0746", k_strata_kernel_bulk_check_batch_d92dc078_u_kc3ce0746__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_kcaebb5b0__nm_init() -> Tstd_Option_fe180200 {
return Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C0) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_kcaebb5b0() -> Tstd_Option_fe180200 { __nm_konst(14553098670393501450u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_kcaebb5b0", k_strata_kernel_bulk_check_batch_d92dc078_u_kcaebb5b0__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_kcd3f0e31__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_kcd3f0e31() -> Tstrata_types_ErrorKind { __nm_konst(10375823628980806648u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_kcd3f0e31", k_strata_kernel_bulk_check_batch_d92dc078_u_kcd3f0e31__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_ke940683c__nm_init() -> Arc<String> {
return Arc::new(String::from("change "));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_ke940683c() -> Arc<String> { __nm_konst(3776048553626054774u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_ke940683c", k_strata_kernel_bulk_check_batch_d92dc078_u_ke940683c__nm_init) }

fn k_strata_kernel_bulk_check_batch_d92dc078_u_kee5a96df__nm_init() -> Arc<String> {
return Arc::new(String::from("bulk:batch_item"));
}

pub fn k_strata_kernel_bulk_check_batch_d92dc078_u_kee5a96df() -> Arc<String> { __nm_konst(12815726668566351264u64, "k_strata_kernel_bulk_check_batch_d92dc078_u_kee5a96df", k_strata_kernel_bulk_check_batch_d92dc078_u_kee5a96df__nm_init) }

pub fn k_strata_kernel_bulk_decide_batch_3c887d13(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>> { k_strata_kernel_bulk_decide_batch_3c887d13_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>>>) };
}

fn k_strata_kernel_bulk_decide_batch_3c887d13_k04e25b24__nm_init() -> Arc<String> {
return Arc::new(String::from("change "));
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_k04e25b24() -> Arc<String> { __nm_konst(9341472190452304478u64, "k_strata_kernel_bulk_decide_batch_3c887d13_k04e25b24", k_strata_kernel_bulk_decide_batch_3c887d13_k04e25b24__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e__nm_init() -> Arc<Vec<Tstrata_types_TransitionResult>> {
return Arc::new(Vec::<Tstrata_types_TransitionResult>::new());
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e() -> Arc<Vec<Tstrata_types_TransitionResult>> { __nm_konst(10853400322829884037u64, "k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e", k_strata_kernel_bulk_decide_batch_3c887d13_k31e6519e__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_k72cc5bf1__nm_init() -> Arc<String> {
return Arc::new(String::from("a bulk job runs on an existing tenant"));
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_k72cc5bf1() -> Arc<String> { __nm_konst(8946236099289275826u64, "k_strata_kernel_bulk_decide_batch_3c887d13_k72cc5bf1", k_strata_kernel_bulk_decide_batch_3c887d13_k72cc5bf1__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_k85382073__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_k85382073() -> Tstrata_types_ErrorKind { __nm_konst(16157571576020559074u64, "k_strata_kernel_bulk_decide_batch_3c887d13_k85382073", k_strata_kernel_bulk_decide_batch_3c887d13_k85382073__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_kb0fd4433__nm_init() -> Arc<String> {
return Arc::new(String::from(" of the batch: "));
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_kb0fd4433() -> Arc<String> { __nm_konst(16968848981463645781u64, "k_strata_kernel_bulk_decide_batch_3c887d13_kb0fd4433", k_strata_kernel_bulk_decide_batch_3c887d13_kb0fd4433__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_kf06e459d__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_kf06e459d() -> Tstrata_types_ErrorKind { __nm_konst(4021745938436599933u64, "k_strata_kernel_bulk_decide_batch_3c887d13_kf06e459d", k_strata_kernel_bulk_decide_batch_3c887d13_kf06e459d__nm_init) }

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_l_0(mut cp_60: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>> {
return { let __c0 = cp_60; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_bulk_BatchSpec| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0> { k_strata_kernel_bulk_decide_batch_3c887d13_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>>) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_l_1(mut cp_58: Tstrata_types_State, mut cp_59: Tstrata_types_Context, mut a0: Tstrata_kernel_bulk_BatchSpec) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0> {
return { let __c0 = a0; let __c1 = cp_58; let __c2 = cp_59; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Intent>>| -> Tstrata_types_Result_fc8d3ee0 { k_strata_kernel_bulk_decide_batch_3c887d13_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0>) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_l_2(mut cp_3: Tstrata_kernel_bulk_BatchSpec, mut cp_9: Tstrata_types_State, mut cp_21: Tstrata_types_Context, mut a0: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0 {
let mut t_4: Tstrata_types_Result_bf6b37d9;
let mut r_57: Tstrata_types_Result_fc8d3ee0;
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
let mut r_55: Tstrata_types_Result_fc8d3ee0;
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
let mut r_52: Tstrata_types_Result_29c0e324;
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
let mut r_50: Tstrata_types_Result_29c0e324;
v_18 = __f0.clone();
t_19 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_14.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.decide_batch", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_20 = a0[__nm_ix(((__nm_btos(t_14.clone())) as u64))].clone();
t_22 = k_strata_kernel_transition_transition_3bc2a4c6_u(v_18.f_0.clone(), t_20, cp_21.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_23: Tstrata_types_TransitionResult;
let mut t_24: Tstd_Option_6085bea9;
let mut r_39: Tstrata_types_Result_29c0e324;
v_23 = __f0;
t_24 = v_18.f_0.f_1.clone();
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_25: Tstrata_types_ErrorKind;
let mut t_26: Arc<String>;
let mut t_27: Tstrata_types_DomainError;
t_25 = k_strata_kernel_bulk_decide_batch_3c887d13_k85382073();
t_26 = k_strata_kernel_bulk_decide_batch_3c887d13_k72cc5bf1();
t_27 = k_strata_kernel_intent_DomainError_new_996df661_u(t_25, t_26);
r_39 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(t_27)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_28: Tstrata_types_TenantState;
let mut t_29: Tstd_Tuple2_2e382d75;
let mut r_38: Tstrata_types_Result_29c0e324;
v_28 = __f0;
t_29 = k_strata_kernel_bulk_advance_ff96885e_u(v_28, v_23.clone());
{ let __nm_s = t_29.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_31: Tstrata_types_TenantId;
let mut t_32: Tstd_Option_6085bea9;
let mut t_33: Tstrata_types_Coverage;
let mut t_34: Tstrata_types_State;
let mut t_35: Arc<Vec<Tstrata_types_TransitionResult>>;
let mut t_36: Tstd_Tuple2_09a90051;
t_31 = v_18.f_0.f_0.clone();
t_32 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_29.f_1)) };
t_33 = v_18.f_0.f_2;
t_34 = Tstrata_types_State { f_0: t_31, f_1: t_32, f_2: t_33 };
t_35 = { let mut __t = v_18.f_1; let __v = v_23; __nm_push("strata.kernel.bulk.decide_batch", &mut __t, __v); __t };
t_36 = Tstd_Tuple2_09a90051 { f_0: t_34, f_1: t_35 };
r_38 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_36)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_37: Tstrata_types_DomainError;
v_37 = __f0;
r_38 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(v_37)) };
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
r_50 = r_39;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_40: Tstrata_types_DomainError;
let mut t_41: Tstrata_types_ErrorKind;
let mut t_42: u8;
let mut r_49: Tstrata_types_DomainError;
v_40 = __f0;
t_41 = k_strata_kernel_bulk_decide_batch_3c887d13_kf06e459d();
t_42 = k_strata_types_ErrorKind_eq_2f326402_u(v_40.f_0.clone(), t_41);
if (t_42) != 0 {
r_49 = v_40;
} else {
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
t_43 = k_strata_kernel_bulk_decide_batch_3c887d13_k04e25b24();
t_44 = __nm_bdec(t_14);
t_45 = __nm_cat(t_43, &*{t_44});
t_46 = k_strata_kernel_bulk_decide_batch_3c887d13_kb0fd4433();
t_47 = __nm_cat(t_45, &*{t_46});
t_48 = __nm_cat(t_47, &*{v_40.f_1});
r_49 = Tstrata_types_DomainError { f_0: v_40.f_0, f_1: t_48, f_2: v_40.f_2, f_3: v_40.f_3 };
}
r_50 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(r_49)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_50;
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
r_52 = t_13;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_52;
t_15 = (t_15).wrapping_add(1u64);
}
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
let mut v_53: Tstd_Tuple2_09a90051;
v_53 = __f0;
r_55 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C0(v_53.f_1)) };
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
let mut v_54: Tstrata_types_DomainError;
v_54 = __f0;
r_55 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_56: Tstrata_types_DomainError;
v_56 = __f0;
r_57 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
return r_57;
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context, mut a2: Tstrata_kernel_bulk_BatchSpec, mut a3: Arc<Vec<Tstrata_types_Intent>>) -> Tstrata_types_Result_fc8d3ee0 {
let mut t_0: Tstrata_types_Result_bf6b37d9;
let mut r_51: Tstrata_types_Result_fc8d3ee0;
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
let mut r_49: Tstrata_types_Result_fc8d3ee0;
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
let mut r_46: Tstrata_types_Result_29c0e324;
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
let mut r_44: Tstrata_types_Result_29c0e324;
v_13 = __f0.clone();
t_14 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_9.clone())))) != 0 {
__nm_fail("strata.kernel.bulk.decide_batch", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_15 = a3[__nm_ix(((__nm_btos(t_9.clone())) as u64))].clone();
t_16 = k_strata_kernel_transition_transition_3bc2a4c6_u(v_13.f_0.clone(), t_15, a1.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_17: Tstrata_types_TransitionResult;
let mut t_18: Tstd_Option_6085bea9;
let mut r_33: Tstrata_types_Result_29c0e324;
v_17 = __f0;
t_18 = v_13.f_0.f_1.clone();
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_19: Tstrata_types_ErrorKind;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_DomainError;
t_19 = k_strata_kernel_bulk_decide_batch_3c887d13_u_kb07bc4f7();
t_20 = k_strata_kernel_bulk_decide_batch_3c887d13_u_ke5ae9be9();
t_21 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_20);
r_33 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(t_21)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_22: Tstrata_types_TenantState;
let mut t_23: Tstd_Tuple2_2e382d75;
let mut r_32: Tstrata_types_Result_29c0e324;
v_22 = __f0;
t_23 = k_strata_kernel_bulk_advance_ff96885e_u(v_22, v_17.clone());
{ let __nm_s = t_23.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_25: Tstrata_types_TenantId;
let mut t_26: Tstd_Option_6085bea9;
let mut t_27: Tstrata_types_Coverage;
let mut t_28: Tstrata_types_State;
let mut t_29: Arc<Vec<Tstrata_types_TransitionResult>>;
let mut t_30: Tstd_Tuple2_09a90051;
t_25 = v_13.f_0.f_0.clone();
t_26 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_23.f_1)) };
t_27 = v_13.f_0.f_2;
t_28 = Tstrata_types_State { f_0: t_25, f_1: t_26, f_2: t_27 };
t_29 = { let mut __t = v_13.f_1; let __v = v_17; __nm_push("strata.kernel.bulk.decide_batch", &mut __t, __v); __t };
t_30 = Tstd_Tuple2_09a90051 { f_0: t_28, f_1: t_29 };
r_32 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C0(t_30)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_31: Tstrata_types_DomainError;
v_31 = __f0;
r_32 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(v_31)) };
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
r_44 = r_33;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_34: Tstrata_types_DomainError;
let mut t_35: Tstrata_types_ErrorKind;
let mut t_36: u8;
let mut r_43: Tstrata_types_DomainError;
v_34 = __f0;
t_35 = k_strata_kernel_bulk_decide_batch_3c887d13_u_kc8ecd943();
t_36 = k_strata_types_ErrorKind_eq_2f326402_u(v_34.f_0.clone(), t_35);
if (t_36) != 0 {
r_43 = v_34;
} else {
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
t_37 = k_strata_kernel_bulk_decide_batch_3c887d13_u_k3f2e3ef9();
t_38 = __nm_bdec(t_9);
t_39 = __nm_cat(t_37, &*{t_38});
t_40 = k_strata_kernel_bulk_decide_batch_3c887d13_u_k3251fd09();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = __nm_cat(t_41, &*{v_34.f_1});
r_43 = Tstrata_types_DomainError { f_0: v_34.f_0, f_1: t_42, f_2: v_34.f_2, f_3: v_34.f_3 };
}
r_44 = Tstrata_types_Result_29c0e324 { v: Arc::new(__nm_Tstrata_types_Result_29c0e324::C1(r_43)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
r_46 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_46;
t_10 = (t_10).wrapping_add(1u64);
}
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_29c0e324::C0(__f0) => {
let mut v_47: Tstd_Tuple2_09a90051;
v_47 = __f0;
r_49 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C0(v_47.f_1)) };
}
__nm_Tstrata_types_Result_29c0e324::C1(__f0) => {
let mut v_48: Tstrata_types_DomainError;
v_48 = __f0;
r_49 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_50: Tstrata_types_DomainError;
v_50 = __f0;
r_51 = Tstrata_types_Result_fc8d3ee0 { v: Arc::new(__nm_Tstrata_types_Result_fc8d3ee0::C1(v_50)) };
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

fn k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a__nm_init() -> Arc<Vec<Tstrata_types_TransitionResult>> {
return Arc::new(Vec::<Tstrata_types_TransitionResult>::new());
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a() -> Arc<Vec<Tstrata_types_TransitionResult>> { __nm_konst(16165250704756823122u64, "k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a", k_strata_kernel_bulk_decide_batch_3c887d13_u_k0e81745a__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_u_k3251fd09__nm_init() -> Arc<String> {
return Arc::new(String::from(" of the batch: "));
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u_k3251fd09() -> Arc<String> { __nm_konst(15163944424095135669u64, "k_strata_kernel_bulk_decide_batch_3c887d13_u_k3251fd09", k_strata_kernel_bulk_decide_batch_3c887d13_u_k3251fd09__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_u_k3f2e3ef9__nm_init() -> Arc<String> {
return Arc::new(String::from("change "));
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u_k3f2e3ef9() -> Arc<String> { __nm_konst(9966930508251664714u64, "k_strata_kernel_bulk_decide_batch_3c887d13_u_k3f2e3ef9", k_strata_kernel_bulk_decide_batch_3c887d13_u_k3f2e3ef9__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_u_kb07bc4f7__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u_kb07bc4f7() -> Tstrata_types_ErrorKind { __nm_konst(8627198585583249909u64, "k_strata_kernel_bulk_decide_batch_3c887d13_u_kb07bc4f7", k_strata_kernel_bulk_decide_batch_3c887d13_u_kb07bc4f7__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_u_kc8ecd943__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u_kc8ecd943() -> Tstrata_types_ErrorKind { __nm_konst(18354393694248738608u64, "k_strata_kernel_bulk_decide_batch_3c887d13_u_kc8ecd943", k_strata_kernel_bulk_decide_batch_3c887d13_u_kc8ecd943__nm_init) }

fn k_strata_kernel_bulk_decide_batch_3c887d13_u_ke5ae9be9__nm_init() -> Arc<String> {
return Arc::new(String::from("a bulk job runs on an existing tenant"));
}

pub fn k_strata_kernel_bulk_decide_batch_3c887d13_u_ke5ae9be9() -> Arc<String> { __nm_konst(9297735071269191623u64, "k_strata_kernel_bulk_decide_batch_3c887d13_u_ke5ae9be9", k_strata_kernel_bulk_decide_batch_3c887d13_u_ke5ae9be9__nm_init) }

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

pub fn k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(8108429749478818493u64, "k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9", k_strata_kernel_bulk_refuse_d6f234a5_u_kd6d0e1d9__nm_init) }

