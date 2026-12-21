#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_char_cyc_4::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab(mut a0: u8) -> Arc<String> {
return __nm_t2eb3b24eb59f9c5f();
}

pub fn k_strata_kernel_ledger_policy_account_perm_667cf088_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstd_Option_fa0a2375, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>) -> u8 {
let mut r_5: u8;
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut t_1: u8;
let mut t_2: Tstd_Option_7a827052;
let mut x_3: Tstrata_types_Record;
let mut t_4: u8;
t_1 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1.clone(), a3.clone());
t_2 = __nm_c9e5d09b7d1e20415();
x_3 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(a3, a4.clone(), a5, t_2);
t_4 = k_strata_kernel_ledger_policy_permitted_b49f4633_u(a0, a1, a2, a4, x_3);
r_5 = ((t_1) | (t_4));
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal) -> u8 {
let mut x_0: Tstd_Set_a4e5261e;
let mut t_12: Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>;
let mut t_13: Tstd_Map_c09b7cca;
let mut t_14: Arc<Vec<Tstrata_types_PolicyDef>>;
x_0 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1);
t_12 = { let __c0 = x_0; (Arc::new(move |_a0: Tstrata_types_PolicyDef| -> u8 { k_strata_kernel_ledger_policy_bounded_285f5a72_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyDef) -> u8>) };
t_13 = a0.f_5.f_6;
t_14 = k_std_map_values_8f64977d(t_13);
return k_std_array_any_44989b9c_u(t_12, t_14);
}

pub fn k_strata_kernel_ledger_policy_bounded_285f5a72_u_l_1(mut cp_9: Tstd_Set_a4e5261e, mut a0: Tstrata_types_PolicyDef) -> u8 {
let mut r_4: u8;
let mut t_5: Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_Action;
let mut t_7: u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_10: u8;
let mut t_11: u8;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Resource::C4(__f0) => {
r_4 = 1u8;
}
_ => {
r_4 = 0u8;
}
}
}
t_5 = { (Arc::new(move |_a0: Tstrata_types_Action| -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering> { k_strata_types_Action_cmp_12db9d19(_a0) }) as Arc<dyn Fn(Tstrata_types_Action) -> Arc<dyn Fn(Tstrata_types_Action) -> Tstd_Ordering>>) };
t_6 = __nm_cd8553772cad69445();
t_7 = k_std_set_has_996aac9e_u(t_5, a0.f_3, t_6);
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_10 = k_std_set_has_4580e789_u(t_8, cp_9, a0.f_1);
t_11 = ((t_7) & (t_10));
return ((r_4) & (t_11));
}

pub fn k_strata_kernel_ledger_policy_owns_9299a1e5_u(mut a0: Tstrata_types_Principal, mut a1: Tstd_Option_fa0a2375) -> u8 {
let mut r_6: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut r_5: u8;
v_0 = __f0;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_1: Tstrata_types_LedgerOwner;
let mut r_4: u8;
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_2: Tstrata_types_PrincipalId;
v_2 = __f0;
r_4 = k_strata_types_PrincipalId_eq_f32e258b_u(v_0, v_2);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
_ => {
r_6 = 0u8;
}
}
}
return r_6;
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerUnit, mut a4: Tstrata_types_Record) -> u8 {
let mut x_0: Tstrata_types_TenantSchema;
let mut t_1: Tstrata_types_Action;
let mut t_2: Tstd_Option_1e37c2cf;
let mut t_3: Tstrata_types_Resource;
let mut t_4: Tstrata_kernel_rules_Subject;
let mut t_5: Tstd_Option_af2ab5ca;
let mut t_6: Tstd_Tuple2_2c640bef;
let mut t_7: Tstrata_types_Action;
let mut t_8: Tstrata_types_Resource;
let mut t_9: Tstrata_kernel_rules_Subject;
let mut t_10: Tstd_Option_af2ab5ca;
let mut t_11: Tstd_Tuple2_2c640bef;
x_0 = a0.f_5.clone();
t_1 = __nm_cd8553772cad69445();
t_2 = Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C1(a3)) };
t_3 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(t_2)) };
t_4 = k_strata_kernel_rules_Subject_stored_2b30de6e(a4.clone());
t_5 = __nm_c748d5846b8237367();
t_6 = k_strata_kernel_rules_authorize_6067ffab_u(a0.clone(), x_0.clone(), a1.clone(), a2.clone(), t_1, t_3, t_4, t_5);
t_7 = __nm_cd8553772cad69445();
t_8 = k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464();
t_9 = k_strata_kernel_rules_Subject_stored_2b30de6e(a4);
t_10 = __nm_c748d5846b8237367();
t_11 = k_strata_kernel_rules_authorize_6067ffab_u(a0, x_0, a1, a2, t_7, t_8, t_9, t_10);
return ((t_6.f_0) | (t_11.f_0));
}

fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464__nm_init() -> Tstrata_types_Resource {
let mut t_0: Tstd_Option_1e37c2cf;
t_0 = __nm_c16103859689dab33();
return Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C4(t_0)) };
}

pub fn k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464() -> Tstrata_types_Resource { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464, k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464__nm_init)) }

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u(mut a0: Tstd_Option_fa0a2375, mut a1: Tstrata_types_LedgerUnit, mut a2: Arc<String>, mut a3: Tstd_Option_7a827052) -> Tstrata_types_Record {
let mut t_0: Tstrata_types_RecordId;
let mut t_1: Arc<String>;
let mut t_2: Tstrata_types_ObjectTypeId;
let mut t_3: Tstd_Option_1e1b3699;
let mut t_4: Tstrata_types_Timestamp;
let mut t_5: Tstrata_types_Timestamp;
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_10: Tstd_Map_53439446;
let mut t_11: Tstrata_types_FieldId;
let mut r_16: Tstd_Option_ac72a09a;
let mut t_17: Tstrata_types_Value;
let mut t_18: Tstd_Map_53439446;
let mut t_19: Tstrata_types_FieldId;
let mut r_24: Tstd_Option_ac72a09a;
let mut t_25: Tstrata_types_Value;
let mut t_26: Tstd_Map_53439446;
let mut t_27: Tstrata_types_FieldId;
let mut t_28: Tstrata_types_Value;
let mut t_29: Tstd_Map_53439446;
let mut t_30: Tstrata_types_FieldId;
let mut t_31: Tstrata_types_Value;
let mut x_32: Tstd_Map_53439446;
let mut r_53: Tstd_Map_53439446;
t_0 = Tstrata_types_RecordId { f_0: 0u64 };
t_1 = k_strata_kernel_ledger_policy_RECORD_TYPE_dfbba7ab(0u8);
t_2 = Tstrata_types_ObjectTypeId { f_0: t_1 };
t_3 = __nm_c641457c101064e06();
t_4 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_5 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_10 = k_std_map_empty_4af37d18();
t_11 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_16 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_12: Tstrata_types_LedgerOwner;
let mut r_15: Tstd_Option_ac72a09a;
v_12 = __f0.clone();
{ let __nm_s = v_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_13: Tstrata_types_PrincipalId;
v_13 = __f0;
r_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_13.f_0)) };
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
r_15 = __nm_ce976b50b3a22bcf2();
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
t_17 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_16);
t_18 = k_std_map_insert_a112722b_u(t_9, t_10, t_11, t_17);
t_19 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_24 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_20: Tstrata_types_LedgerOwner;
let mut r_23: Tstd_Option_ac72a09a;
v_20 = __f0;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
r_23 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_22: Tstrata_types_LedgerPoolName;
v_22 = __f0;
r_23 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_22.f_0)) };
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
t_25 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_24);
t_26 = k_std_map_insert_a112722b_u(t_8, t_18, t_19, t_25);
t_27 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810();
t_28 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a1.f_0)) };
t_29 = k_std_map_insert_a112722b_u(t_7, t_26, t_27, t_28);
t_30 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b();
t_31 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a2)) };
x_32 = k_std_map_insert_a112722b_u(t_6, t_29, t_30, t_31);
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7a827052::C0 => {
r_53 = x_32;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
let mut v_33: Tstrata_types_LedgerEntry;
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_36: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_37: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_38: Tstrata_types_FieldId;
let mut t_39: i64;
let mut t_40: Tstrata_types_Value;
let mut t_41: Tstd_Map_53439446;
let mut t_42: Tstrata_types_FieldId;
let mut t_43: Tstrata_types_Value;
let mut t_44: Tstd_Map_53439446;
let mut t_45: Tstrata_types_FieldId;
let mut r_47: Tstd_Option_ac72a09a;
let mut t_48: Tstrata_types_Value;
let mut t_49: Tstd_Map_53439446;
let mut t_50: Tstrata_types_FieldId;
let mut t_51: i64;
let mut t_52: Tstrata_types_Value;
v_33 = __f0;
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_38 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444();
t_39 = v_33.f_2.f_0;
t_40 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_39)) };
t_41 = k_std_map_insert_a112722b_u(t_37, x_32, t_38, t_40);
t_42 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8();
t_43 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_33.f_4)) };
t_44 = k_std_map_insert_a112722b_u(t_36, t_41, t_42, t_43);
t_45 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc();
{ let __nm_s = v_33.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_47 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_46: Tstrata_types_PrincipalId;
v_46 = __f0;
r_47 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_46.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_48 = k_strata_kernel_ledger_policy_text_or_null_20ec376e(r_47);
t_49 = k_std_map_insert_a112722b_u(t_35, t_44, t_45, t_48);
t_50 = k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5();
t_51 = v_33.f_6.f_0;
t_52 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_51)) };
r_53 = k_std_map_insert_a112722b_u(t_34, t_49, t_50, t_52);
}
_ => {
__nm_trap();
}
}
}
return Tstrata_types_Record { f_0: t_0, f_1: t_2, f_2: 0u64, f_3: t_3, f_4: t_4, f_5: t_5, f_6: r_53 };
}

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: __nm_t75419ae57e4af79c() };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b() -> Tstrata_types_FieldId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b, k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b__nm_init)) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: __nm_tdf174922d38a9e92() };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810() -> Tstrata_types_FieldId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810, k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810__nm_init)) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: __nm_tc817a3adc1156a35() };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5() -> Tstrata_types_FieldId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5, k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5__nm_init)) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: __nm_tbc88312ff8400cb2() };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444() -> Tstrata_types_FieldId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444, k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444__nm_init)) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: __nm_t48fc2138cd99ac03() };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc() -> Tstrata_types_FieldId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc, k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc__nm_init)) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: __nm_t214fb570cff5d0e6() };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077() -> Tstrata_types_FieldId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077, k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077__nm_init)) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: __nm_t646173217113f18f() };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8() -> Tstrata_types_FieldId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8, k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8__nm_init)) }

fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92__nm_init() -> Tstrata_types_FieldId {
return Tstrata_types_FieldId { f_0: __nm_t1040e350f8141b2e() };
}

pub fn k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92() -> Tstrata_types_FieldId { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92, k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92__nm_init)) }

pub fn k_strata_kernel_ledger_policy_text_or_null_20ec376e(mut a0: Tstd_Option_ac72a09a) -> Tstrata_types_Value {
let mut r_1: Tstrata_types_Value;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_1 = __nm_c053eefea213274eb();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_0: Arc<String>;
v_0 = __f0;
r_1 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(v_0)) };
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

struct __nm_Ks {
__nm_c053eefea213274eb: std::cell::RefCell<Option<Tstrata_types_Value>>,
__nm_c16103859689dab33: std::cell::RefCell<Option<Tstd_Option_1e37c2cf>>,
__nm_c641457c101064e06: std::cell::RefCell<Option<Tstd_Option_1e1b3699>>,
__nm_c748d5846b8237367: std::cell::RefCell<Option<Tstd_Option_af2ab5ca>>,
__nm_c9e5d09b7d1e20415: std::cell::RefCell<Option<Tstd_Option_7a827052>>,
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t1040e350f8141b2e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t214fb570cff5d0e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2eb3b24eb59f9c5f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48fc2138cd99ac03: std::cell::RefCell<Option<Arc<String>>>,
__nm_t646173217113f18f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75419ae57e4af79c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc88312ff8400cb2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc817a3adc1156a35: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdf174922d38a9e92: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464: std::cell::RefCell<Option<Tstrata_types_Resource>>,
k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b: std::cell::RefCell<Option<Tstrata_types_FieldId>>,
k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810: std::cell::RefCell<Option<Tstrata_types_FieldId>>,
k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5: std::cell::RefCell<Option<Tstrata_types_FieldId>>,
k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444: std::cell::RefCell<Option<Tstrata_types_FieldId>>,
k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc: std::cell::RefCell<Option<Tstrata_types_FieldId>>,
k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077: std::cell::RefCell<Option<Tstrata_types_FieldId>>,
k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8: std::cell::RefCell<Option<Tstrata_types_FieldId>>,
k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92: std::cell::RefCell<Option<Tstrata_types_FieldId>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c053eefea213274eb: std::cell::RefCell::new(None), __nm_c16103859689dab33: std::cell::RefCell::new(None), __nm_c641457c101064e06: std::cell::RefCell::new(None), __nm_c748d5846b8237367: std::cell::RefCell::new(None), __nm_c9e5d09b7d1e20415: std::cell::RefCell::new(None), __nm_cd8553772cad69445: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t1040e350f8141b2e: std::cell::RefCell::new(None), __nm_t214fb570cff5d0e6: std::cell::RefCell::new(None), __nm_t2eb3b24eb59f9c5f: std::cell::RefCell::new(None), __nm_t48fc2138cd99ac03: std::cell::RefCell::new(None), __nm_t646173217113f18f: std::cell::RefCell::new(None), __nm_t75419ae57e4af79c: std::cell::RefCell::new(None), __nm_tbc88312ff8400cb2: std::cell::RefCell::new(None), __nm_tc817a3adc1156a35: std::cell::RefCell::new(None), __nm_tdf174922d38a9e92: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_permitted_b49f4633_u_k8b114464: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k0928c69b: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k39aef810: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_k6c758ec5: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kb20e6444: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kbcdcbafc: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_kd1c5b077: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke3c69ef8: std::cell::RefCell::new(None), k_strata_kernel_ledger_policy_record_of_70a5ae8c_u_ke66b7e92: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c053eefea213274eb() -> Tstrata_types_Value { __NM_KS.with(|k| __nm_kget(&k.__nm_c053eefea213274eb, || Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }
#[inline]
fn __nm_c16103859689dab33() -> Tstd_Option_1e37c2cf { __NM_KS.with(|k| __nm_kget(&k.__nm_c16103859689dab33, || Tstd_Option_1e37c2cf { v: Arc::new(__nm_Tstd_Option_1e37c2cf::C0) })) }
#[inline]
fn __nm_c641457c101064e06() -> Tstd_Option_1e1b3699 { __NM_KS.with(|k| __nm_kget(&k.__nm_c641457c101064e06, || Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) })) }
#[inline]
fn __nm_c748d5846b8237367() -> Tstd_Option_af2ab5ca { __NM_KS.with(|k| __nm_kget(&k.__nm_c748d5846b8237367, || Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) })) }
#[inline]
fn __nm_c9e5d09b7d1e20415() -> Tstd_Option_7a827052 { __NM_KS.with(|k| __nm_kget(&k.__nm_c9e5d09b7d1e20415, || Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) })) }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t1040e350f8141b2e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1040e350f8141b2e, || Arc::new(String::from("owner")))) }
#[inline]
fn __nm_t214fb570cff5d0e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t214fb570cff5d0e6, || Arc::new(String::from("pool")))) }
#[inline]
fn __nm_t2eb3b24eb59f9c5f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2eb3b24eb59f9c5f, || Arc::new(String::from("ledger")))) }
#[inline]
fn __nm_t48fc2138cd99ac03() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48fc2138cd99ac03, || Arc::new(String::from("caused_by")))) }
#[inline]
fn __nm_t646173217113f18f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t646173217113f18f, || Arc::new(String::from("reason")))) }
#[inline]
fn __nm_t75419ae57e4af79c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75419ae57e4af79c, || Arc::new(String::from("scope")))) }
#[inline]
fn __nm_tbc88312ff8400cb2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc88312ff8400cb2, || Arc::new(String::from("amount")))) }
#[inline]
fn __nm_tc817a3adc1156a35() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc817a3adc1156a35, || Arc::new(String::from("at")))) }
#[inline]
fn __nm_tdf174922d38a9e92() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdf174922d38a9e92, || Arc::new(String::from("unit")))) }

