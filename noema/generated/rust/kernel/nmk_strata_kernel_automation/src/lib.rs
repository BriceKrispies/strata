#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc_1::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_types_1::*;

pub fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("automation:");
}

pub fn k_strata_kernel_automation_RESERVED_PREFIX_c4b71ff2(mut a0: u8) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::<str>::from("team:"); __nm_push("strata.kernel.automation.RESERVED_PREFIXES", &mut __t, __v); __t };
t_2 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
return { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.automation.RESERVED_PREFIXES", &mut __t, __v); __t };
}

pub fn k_strata_kernel_automation_automation_name_41922c09(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Big = Big::default();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_1 = a0.f_0.clone();
t_2 = k_std_str_starts_with_27c40306_u(t_1, x_0.clone());
if (t_2) != 0 {
t_3 = a0.f_0.clone();
t_4 = __nm_bofu(((__nm_sblen(&*(x_0.clone()))) as u128));
t_5 = a0.f_0.clone();
t_6 = __nm_bofu(((__nm_sblen(&*(t_5))) as u128));
t_7 = __nm_bofu(((__nm_sblen(&*(x_0))) as u128));
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu(((__nm_sblen(&*(t_3.clone()))) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_10 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*(t_3.clone()), ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_3.clone()), t_10)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_11 = __nm_sslice(&*(t_3), ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_11)) };
} else {
r_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
return r_12;
}

pub fn k_strata_kernel_automation_automation_prin_d898dc0a(mut a0: Tstrata_types_WorkflowId) -> Tstrata_types_PrincipalId {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_1 = a0.f_0.clone();
t_2 = __nm_cat(&*(t_0), &*(t_1));
return Tstrata_types_PrincipalId { f_0: t_2 };
}

pub fn k_strata_kernel_automation_automation_role_d889f745_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Tstd_Option_c3522f9c {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_3: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_5: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_6: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut v_7: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_8: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_9: Tstrata_types_RunAs = Tstrata_types_RunAs::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_14: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
t_0 = k_strata_kernel_automation_automation_name_41922c09(a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_11.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_13 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_3 = __f0.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_5 = Tstrata_types_WorkflowId { f_0: v_1 };
t_6 = k_std_map_get_6bbdd595_u(t_4, v_3, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_83b42bd5::C0 => {
r_12 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_8.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
t_9 = v_7.f_2.clone();
r_11 = t_9.f_0.clone();
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_10 = __f0.clone();
r_11 = k_std_set_empty_1c7e9b02();
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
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
r_14 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(r_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_automation_reserved_prefix_555061cb(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut x_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = a0.f_0.clone();
t_1 = k_strata_kernel_automation_RESERVED_PREFIX_c4b71ff2(0u8);
t_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.automation.reserved_prefix");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_8 = k_std_str_starts_with_27c40306_u(x_0.clone(), t_4.clone());
if (t_8) != 0 {
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
} else {
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_11 = r_9;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_10 = __f0.clone();
r_11 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_11;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_automation_reserved_proble_c2a92e75_u(mut a0: Tstd_Option_1e1b3699, mut a1: Tstrata_types_Principal, mut a2: u8) -> Tstd_Option_ac72a09a {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut r_15: u8 = 0u8;
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0.clone();
if (a2) != 0 {
t_1 = k_strata_kernel_automation_automation_name_41922c09(v_0.clone());
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_2 = __f0.clone();
t_3 = v_0.f_0.clone();
t_4 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(", which no signed-in person may hold")));
t_6 = __nm_cat(&*(Arc::<str>::from(" starts with the reserved prefix ")), &*(t_5));
t_7 = __nm_cat(&*(t_3), &*(t_6));
t_8 = __nm_cat(&*(Arc::<str>::from("the principal id ")), &*(t_7));
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_9;
} else {
r_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
r_34 = r_11;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_kernel_automation_automation_name_41922c09(v_12.clone());
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0.clone();
r_15 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
t_16 = v_12.f_0.clone();
t_17 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_18 = __nm_cat(&*(Arc::<str>::from(" starts with the reserved prefix ")), &*(t_17));
t_19 = __nm_cat(&*(t_16), &*(t_18));
t_20 = __nm_cat(&*(Arc::<str>::from("the principal id ")), &*(t_19));
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_20)) };
} else {
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_32 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_32 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_21 = __f0.clone();
if (a2) != 0 {
t_22 = k_strata_kernel_automation_automation_name_41922c09(v_21.clone());
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_30 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_23 = __f0.clone();
t_24 = v_21.f_0.clone();
t_25 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(", which no signed-in person may hold")));
t_27 = __nm_cat(&*(Arc::<str>::from(" starts with the reserved prefix ")), &*(t_26));
t_28 = __nm_cat(&*(t_24), &*(t_27));
t_29 = __nm_cat(&*(Arc::<str>::from("the principal id ")), &*(t_28));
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
r_32 = r_31;
}
_ => {
__nm_trap();
}
}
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
return r_34;
}

