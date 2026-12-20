#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
use nmk_std_cmp::*;
use nmk_std_eq::*;
use nmk_std_set::*;
use nmk_std_utf8::*;
use nmk_strata_types_1::*;

pub fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(mut a0: u8) -> Arc<String> {
return k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d();
}

fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d__nm_init() -> Arc<String> {
return Arc::new(String::from("automation:"));
}

pub fn k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d() -> Arc<String> { __nm_konst(18313222469351335551u64, "k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d", k_strata_kernel_automation_AUTOMATION_PREF_5af374f8_k945f295d__nm_init) }

pub fn k_strata_kernel_automation_RESERVED_PREFIX_c4b71ff2(mut a0: u8) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_automation_RESERVED_PREFIX_c4b71ff2_k05e12a30();
t_1 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.automation.RESERVED_PREFIXES", &mut __t, __v); __t };
}

fn k_strata_kernel_automation_RESERVED_PREFIX_c4b71ff2_k05e12a30__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = Arc::new(String::from("team:")); __nm_push("strata.kernel.automation.RESERVED_PREFIXES", &mut __t, __v); __t };
}

pub fn k_strata_kernel_automation_RESERVED_PREFIX_c4b71ff2_k05e12a30() -> Arc<Vec<Arc<String>>> { __nm_konst(7917108890926972994u64, "k_strata_kernel_automation_RESERVED_PREFIX_c4b71ff2_k05e12a30", k_strata_kernel_automation_RESERVED_PREFIX_c4b71ff2_k05e12a30__nm_init) }

pub fn k_strata_kernel_automation_automation_name_41922c09(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u64 = 0u64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_1 = k_std_str_starts_with_27c40306_u(a0.f_0.clone(), x_0.clone());
if (t_1) != 0 {
t_2 = __nm_bofu(((__nm_sblen(&*{x_0.clone()})) as u128));
t_3 = __nm_bofu(((__nm_sblen(&*{a0.f_0.clone()})) as u128));
t_4 = __nm_bofu(((__nm_sblen(&*{x_0})) as u128));
t_5 = __nm_bsub(t_3, t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.f_0.clone()})) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_2.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_2.clone()), t_5.clone())))))))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_7 = (((__nm_btos(t_2.clone())) as u64)).wrapping_add(((__nm_btos(t_5.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_0.clone()}, ((__nm_btos(t_2.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_0.clone()}, t_7)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.automation.automation_named", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_8 = __nm_sslice(&*{a0.f_0}, ((__nm_btos(t_2)) as u64), ((__nm_btos(t_5)) as u64));
r_9 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
} else {
r_9 = k_strata_kernel_automation_automation_name_41922c09_kc924defb();
}
return r_9;
}

fn k_strata_kernel_automation_automation_name_41922c09_kc924defb__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_automation_automation_name_41922c09_kc924defb() -> Tstd_Option_ac72a09a { __nm_konst(17944977196442978819u64, "k_strata_kernel_automation_automation_name_41922c09_kc924defb", k_strata_kernel_automation_automation_name_41922c09_kc924defb__nm_init) }

pub fn k_strata_kernel_automation_automation_prin_d898dc0a(mut a0: Tstrata_types_WorkflowId) -> Tstrata_types_PrincipalId {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_1 = __nm_cat(t_0, &*{a0.f_0});
return Tstrata_types_PrincipalId { f_0: t_1 };
}

pub fn k_strata_kernel_automation_automation_role_d889f745_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PrincipalId) -> Tstd_Option_c3522f9c {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_5: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut v_6: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_7: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut r_8: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_11: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
t_0 = k_strata_kernel_automation_automation_name_41922c09(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0;
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_10 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_2 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_4 = Tstrata_types_WorkflowId { f_0: v_1 };
t_5 = k_std_map_get_6bbdd595_u(t_3, v_2, t_4);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_83b42bd5::C0 => {
r_9 = k_std_set_empty_1c7e9b02();
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_6 = __f0;
{ let __nm_s = v_6.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
r_8 = v_6.f_2.f_0;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_7 = __f0;
r_8 = k_std_set_empty_1c7e9b02();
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
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
r_11 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(r_10)) };
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

fn k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6__nm_init() -> Tstd_Option_c3522f9c {
return Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) };
}

pub fn k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6() -> Tstd_Option_c3522f9c { __nm_konst(17981851020325222045u64, "k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6", k_strata_kernel_automation_automation_role_d889f745_u_k5ce3bcc6__nm_init) }

pub fn k_strata_kernel_automation_reserved_prefix_555061cb(mut a0: Tstrata_types_PrincipalId) -> Tstd_Option_ac72a09a {
let mut x_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut r_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_10: Arc<String> = Arc::new(String::new());
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
x_0 = a0.f_0;
t_1 = k_strata_kernel_automation_RESERVED_PREFIX_c4b71ff2(0u8);
t_2 = k_strata_kernel_automation_reserved_prefix_555061cb_k2be81fed();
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
r_9 = k_strata_kernel_automation_reserved_prefix_555061cb_k2be81fed();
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

fn k_strata_kernel_automation_reserved_prefix_555061cb_k2be81fed__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_automation_reserved_prefix_555061cb_k2be81fed() -> Tstd_Option_ac72a09a { __nm_konst(8301278424301918087u64, "k_strata_kernel_automation_reserved_prefix_555061cb_k2be81fed", k_strata_kernel_automation_reserved_prefix_555061cb_k2be81fed__nm_init) }

pub fn k_strata_kernel_automation_reserved_proble_c2a92e75_u(mut a0: Tstd_Option_1e1b3699, mut a1: Tstrata_types_Principal, mut a2: u8) -> Tstd_Option_ac72a09a {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut r_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<String> = Arc::new(String::new());
let mut r_17: u8 = 0u8;
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<String> = Arc::new(String::new());
let mut r_35: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_37: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_13 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f();
}
__nm_Tstrata_types_Principal::C1 => {
r_13 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_0 = __f0;
if (a2) != 0 {
t_1 = k_strata_kernel_automation_automation_name_41922c09(v_0.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_2 = __f0;
t_3 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_kb62ed98d();
t_4 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k5dd7a185();
t_5 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_6 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_kedbee4f1();
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = __nm_cat(t_4, &*{t_7});
t_9 = __nm_cat(v_0.f_0, &*{t_8});
t_10 = __nm_cat(t_3, &*{t_9});
r_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_10)) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f();
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_13;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_14 = __f0;
t_15 = k_strata_kernel_automation_automation_name_41922c09(v_14.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0;
r_17 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_17) != 0 {
t_18 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_kb62ed98d();
t_19 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k5dd7a185();
t_20 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = __nm_cat(v_14.f_0, &*{t_21});
t_23 = __nm_cat(t_18, &*{t_22});
r_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_23)) };
} else {
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_37 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f();
}
__nm_Tstrata_types_Principal::C1 => {
r_37 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f();
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_24 = __f0;
if (a2) != 0 {
t_25 = k_strata_kernel_automation_automation_name_41922c09(v_24.clone());
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_26 = __f0;
t_27 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_kb62ed98d();
t_28 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k5dd7a185();
t_29 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_30 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_kedbee4f1();
t_31 = __nm_cat(t_29, &*{t_30});
t_32 = __nm_cat(t_28, &*{t_31});
t_33 = __nm_cat(v_24.f_0, &*{t_32});
t_34 = __nm_cat(t_27, &*{t_33});
r_35 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_34)) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_35;
} else {
r_36 = k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f();
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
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

fn k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f() -> Tstd_Option_ac72a09a { __nm_konst(8964513916769510945u64, "k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f", k_strata_kernel_automation_reserved_proble_c2a92e75_u_k0d8f220f__nm_init) }

fn k_strata_kernel_automation_reserved_proble_c2a92e75_u_k5dd7a185__nm_init() -> Arc<String> {
return Arc::new(String::from(" starts with the reserved prefix "));
}

pub fn k_strata_kernel_automation_reserved_proble_c2a92e75_u_k5dd7a185() -> Arc<String> { __nm_konst(10216223353456249889u64, "k_strata_kernel_automation_reserved_proble_c2a92e75_u_k5dd7a185", k_strata_kernel_automation_reserved_proble_c2a92e75_u_k5dd7a185__nm_init) }

fn k_strata_kernel_automation_reserved_proble_c2a92e75_u_kb62ed98d__nm_init() -> Arc<String> {
return Arc::new(String::from("the principal id "));
}

pub fn k_strata_kernel_automation_reserved_proble_c2a92e75_u_kb62ed98d() -> Arc<String> { __nm_konst(15858782752134612744u64, "k_strata_kernel_automation_reserved_proble_c2a92e75_u_kb62ed98d", k_strata_kernel_automation_reserved_proble_c2a92e75_u_kb62ed98d__nm_init) }

fn k_strata_kernel_automation_reserved_proble_c2a92e75_u_kedbee4f1__nm_init() -> Arc<String> {
return Arc::new(String::from(", which no signed-in person may hold"));
}

pub fn k_strata_kernel_automation_reserved_proble_c2a92e75_u_kedbee4f1() -> Arc<String> { __nm_konst(15090902013172600090u64, "k_strata_kernel_automation_reserved_proble_c2a92e75_u_kedbee4f1", k_strata_kernel_automation_reserved_proble_c2a92e75_u_kedbee4f1__nm_init) }

