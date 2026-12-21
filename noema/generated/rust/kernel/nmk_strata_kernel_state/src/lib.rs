#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_strata_kernel_json::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

pub fn k_strata_kernel_state_Coverage_covers_2cb063c5_u(mut a0: Tstrata_types_Coverage, mut a1: Tstrata_types_StateNeed) -> u8 {
let mut r_44: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Coverage::C0 => {
r_44 = 1u8;
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
let mut v_0: Tstd_Set_434a496e;
let mut t_1: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_2: u8;
let mut r_43: u8;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_2 = k_std_set_has_7d2aed3f_u(t_1, v_0.clone(), a1.clone());
if (t_2) != 0 {
r_43 = 1u8;
} else {
let mut r_42: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
let mut v_3: Tstrata_types_ObjectTypeId;
let mut t_5: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_StateNeed;
v_3 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_6 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_3)) };
r_42 = k_std_set_has_7d2aed3f_u(t_5, v_0, t_6);
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
let mut v_7: Tstrata_types_ObjectTypeId;
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_StateNeed;
v_7 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_7)) };
r_42 = k_std_set_has_7d2aed3f_u(t_10, v_0, t_11);
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
let mut v_13: Tstrata_types_ObjectTypeId;
let mut t_16: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_17: Tstrata_types_StateNeed;
v_13 = __f0;
t_16 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_17 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_13)) };
r_42 = k_std_set_has_7d2aed3f_u(t_16, v_0, t_17);
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
let mut v_18: Tstrata_types_ObjectTypeId;
let mut t_20: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_21: Tstrata_types_StateNeed;
v_18 = __f0;
t_20 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_21 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_18)) };
r_42 = k_std_set_has_7d2aed3f_u(t_20, v_0, t_21);
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_23: Tstrata_types_ObjectTypeId;
let mut t_30: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_31: Tstrata_types_StateNeed;
v_23 = __f0;
t_30 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_23)) };
r_42 = k_std_set_has_7d2aed3f_u(t_30, v_0, t_31);
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
let mut v_32: Tstrata_types_ObjectTypeId;
let mut t_39: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_40: Tstrata_types_StateNeed;
v_32 = __f0;
t_39 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_40 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_32)) };
r_42 = k_std_set_has_7d2aed3f_u(t_39, v_0, t_40);
}
_ => {
r_42 = 0u8;
}
}
}
r_43 = r_42;
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

pub fn k_strata_kernel_state_NULL_cf02bf33(mut a0: u8) -> Tstrata_types_Value {
return k_strata_kernel_state_NULL_cf02bf33_ka4307a31();
}

fn k_strata_kernel_state_NULL_cf02bf33_ka4307a31__nm_init() -> Tstrata_types_Value {
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
}

pub fn k_strata_kernel_state_NULL_cf02bf33_ka4307a31() -> Tstrata_types_Value { __nm_konst(11623071936918532009u64, "k_strata_kernel_state_NULL_cf02bf33_ka4307a31", k_strata_kernel_state_NULL_cf02bf33_ka4307a31__nm_init) }

pub fn k_strata_kernel_state_Record_get_4ef205d7_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId) -> Tstrata_types_Value {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_c822ccc5;
let mut r_3: Tstrata_types_Value;
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_3d9cea3a_u(t_0, a0.f_6, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c822ccc5::C0 => {
r_3 = k_strata_kernel_state_NULL_cf02bf33(0u8);
}
__nm_Tstd_Option_c822ccc5::C1(__f0) => {
let mut v_2: Tstrata_types_Value;
v_2 = __f0;
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_state_State_absent_aac29a6d(mut a0: Tstrata_types_TenantId) -> Tstrata_types_State {
let mut t_0: Tstd_Option_6085bea9;
let mut t_1: Tstrata_types_Coverage;
t_0 = k_strata_kernel_state_State_absent_aac29a6d_ka4a8057d();
t_1 = k_strata_kernel_state_State_absent_aac29a6d_k5fbdfdc3();
return Tstrata_types_State { f_0: a0, f_1: t_0, f_2: t_1 };
}

fn k_strata_kernel_state_State_absent_aac29a6d_k5fbdfdc3__nm_init() -> Tstrata_types_Coverage {
return Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
}

pub fn k_strata_kernel_state_State_absent_aac29a6d_k5fbdfdc3() -> Tstrata_types_Coverage { __nm_konst(18361567594835215833u64, "k_strata_kernel_state_State_absent_aac29a6d_k5fbdfdc3", k_strata_kernel_state_State_absent_aac29a6d_k5fbdfdc3__nm_init) }

fn k_strata_kernel_state_State_absent_aac29a6d_ka4a8057d__nm_init() -> Tstd_Option_6085bea9 {
return Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C0) };
}

pub fn k_strata_kernel_state_State_absent_aac29a6d_ka4a8057d() -> Tstd_Option_6085bea9 { __nm_konst(11421294665828035070u64, "k_strata_kernel_state_State_absent_aac29a6d_ka4a8057d", k_strata_kernel_state_State_absent_aac29a6d_ka4a8057d__nm_init) }

pub fn k_strata_kernel_state_State_complete_22d8e89c(mut a0: Tstrata_types_TenantState) -> Tstrata_types_State {
let mut x_0: Tstrata_types_TenantId;
let mut t_1: Tstd_Option_6085bea9;
let mut t_2: Tstrata_types_Coverage;
x_0 = a0.f_0.clone();
t_1 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(a0)) };
t_2 = k_strata_kernel_state_State_complete_22d8e89c_k5857b3fa();
return Tstrata_types_State { f_0: x_0, f_1: t_1, f_2: t_2 };
}

fn k_strata_kernel_state_State_complete_22d8e89c_k5857b3fa__nm_init() -> Tstrata_types_Coverage {
return Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
}

pub fn k_strata_kernel_state_State_complete_22d8e89c_k5857b3fa() -> Tstrata_types_Coverage { __nm_konst(17850308437333043493u64, "k_strata_kernel_state_State_complete_22d8e89c_k5857b3fa", k_strata_kernel_state_State_complete_22d8e89c_k5857b3fa__nm_init) }

pub fn k_strata_kernel_state_TenantState_record_0f3416b9_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RecordId) -> Tstd_Option_f8e46209 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_91f6afcc;
let mut r_4: Tstd_Option_f8e46209;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_c0f25c9a_u(t_0, a0.f_7, a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_4 = k_strata_kernel_state_TenantState_record_0f3416b9_u_k86921e33();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_2: Tstd_Map_b6bfd7da;
let mut t_3: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
r_4 = k_std_map_get_2f66a4fd_u(t_3, v_2, a2);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

fn k_strata_kernel_state_TenantState_record_0f3416b9_u_k86921e33__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_state_TenantState_record_0f3416b9_u_k86921e33() -> Tstd_Option_f8e46209 { __nm_konst(11092958904949690357u64, "k_strata_kernel_state_TenantState_record_0f3416b9_u_k86921e33", k_strata_kernel_state_TenantState_record_0f3416b9_u_k86921e33__nm_init) }

pub fn k_strata_kernel_state_TenantState_record_c_07506b19(mut a0: Tstrata_types_TenantState) -> Big {
let mut t_0: Arc<Vec<Tstd_Map_b6bfd7da>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_values_f33f5470(a0.f_7);
t_1 = Big::S(0i64);
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.state.TenantState.record_count");
let mut t_3: Tstd_Map_b6bfd7da;
let mut t_7: Big;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = k_std_map_size_83c467e1(t_3);
t_2 = __nm_badd(t_2, t_7);
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

