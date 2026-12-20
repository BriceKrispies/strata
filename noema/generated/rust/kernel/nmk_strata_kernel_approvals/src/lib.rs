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
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_approvals_Refusal {
C0,
C1,
C2(Tstd_Set_a4e5261e),
C3,
C4,
}
#[derive(Clone)]
pub struct Tstrata_kernel_approvals_Refusal { pub v: Arc<__nm_Tstrata_kernel_approvals_Refusal> }

impl Tstrata_kernel_approvals_Refusal {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_22bac7af {
C0(Tstrata_types_PrincipalId),
C1(Tstrata_kernel_approvals_Refusal),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_22bac7af { pub v: Arc<__nm_Tstrata_types_Result_22bac7af> }

impl Tstrata_types_Result_22bac7af {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C0(Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") })) } }
}

pub fn k_strata_kernel_approvals_Refusal_describe_8cfa3d41(mut a0: Tstrata_kernel_approvals_Refusal) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_4: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_5: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Arc<str> = Arc::<str>::from("");
let mut x_14: Tstd_Tuple2_18786e56 = Tstd_Tuple2_18786e56::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_approvals_Refusal::C0 => {
r_17 = Arc::<str>::from("only a signed-in person decides an approval");
}
__nm_Tstrata_kernel_approvals_Refusal::C1 => {
t_0 = k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(0u8);
r_17 = __nm_cat(&*(Arc::<str>::from("deciding an approval needs the permission ")), &*(t_0));
}
__nm_Tstrata_kernel_approvals_Refusal::C2(__f0) => {
v_1 = __f0.clone();
t_2 = k_std_set_elements_7ed4fff1(v_1);
t_3 = Tstd_Tuple2_18786e56 { f_0: 1u8, f_1: Arc::<str>::from("") };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.approvals.Refusal.describe");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = t_4.f_0.clone();
if (t_9) != 0 {
r_13 = t_5.f_0.clone();
} else {
t_10 = t_4.f_1.clone();
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(", ")));
t_12 = t_5.f_0.clone();
r_13 = __nm_cat(&*(t_11), &*(t_12));
}
t_4 = Tstd_Tuple2_18786e56 { f_0: 0u8, f_1: r_13 };
t_6 = (t_6).wrapping_add(1u64);
}
x_14 = t_4;
t_15 = x_14.f_1.clone();
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(", which the caller does not hold")));
r_17 = __nm_cat(&*(Arc::<str>::from("the policy of this step names the role ")), &*(t_16));
}
__nm_Tstrata_kernel_approvals_Refusal::C3 => {
r_17 = Arc::<str>::from("the person who started the run may not approve it");
}
__nm_Tstrata_kernel_approvals_Refusal::C4 => {
r_17 = Arc::<str>::from("the deadline of this approval has passed; the step takes its refused branch");
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_approvals_Refusal_forbidde_19864b14(mut a0: Tstrata_kernel_approvals_Refusal) -> u8 {
let mut v_0: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_1: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_approvals_Refusal::C0 => {
r_1 = 1u8;
}
__nm_Tstrata_kernel_approvals_Refusal::C1 => {
r_1 = 1u8;
}
__nm_Tstrata_kernel_approvals_Refusal::C2(__f0) => {
v_0 = __f0.clone();
r_1 = 1u8;
}
__nm_Tstrata_kernel_approvals_Refusal::C3 => {
r_1 = 1u8;
}
__nm_Tstrata_kernel_approvals_Refusal::C4 => {
r_1 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("workflow-approve");
}

pub fn k_strata_kernel_approvals_decide_893f247b(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>> { k_strata_kernel_approvals_decide_893f247b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_0(mut cp_56: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>> {
return { let __c0 = a0; let __c1 = cp_56; (Arc::new(move |_a0: Tstd_Set_a4e5261e| -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>> { k_strata_kernel_approvals_decide_893f247b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_1(mut cp_54: Tstrata_types_Principal, mut cp_55: Tstrata_types_TenantState, mut a0: Tstd_Set_a4e5261e) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>> {
return { let __c0 = cp_54; let __c1 = cp_55; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_1e1b3699| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>> { k_strata_kernel_approvals_decide_893f247b_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_2(mut cp_51: Tstrata_types_Principal, mut cp_52: Tstrata_types_TenantState, mut cp_53: Tstd_Set_a4e5261e, mut a0: Tstd_Option_1e1b3699) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>> {
return { let __c0 = cp_51; let __c1 = cp_52; let __c2 = cp_53; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af> { k_strata_kernel_approvals_decide_893f247b_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_3(mut cp_47: Tstrata_types_Principal, mut cp_48: Tstrata_types_TenantState, mut cp_49: Tstd_Set_a4e5261e, mut cp_50: Tstd_Option_1e1b3699, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af> {
return { let __c0 = cp_47; let __c1 = cp_48; let __c2 = cp_49; let __c3 = cp_50; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_22bac7af { k_strata_kernel_approvals_decide_893f247b_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af>) };
}

pub fn k_strata_kernel_approvals_decide_893f247b_l_4(mut cp_5: Tstrata_types_Principal, mut cp_10: Tstrata_types_TenantState, mut cp_16: Tstd_Set_a4e5261e, mut cp_30: Tstd_Option_1e1b3699, mut cp_34: Tstrata_types_Timestamp, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af {
let mut t_6: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut t_7: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_9: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut x_20: u8 = 0u8;
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_23: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut v_31: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_32: u8 = 0u8;
let mut t_33: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut t_35: i64 = 0i64;
let mut t_36: i64 = 0i64;
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut r_39: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_40: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_41: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_42: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut r_45: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_46: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
{ let __nm_s = cp_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_6 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
r_46 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_6)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_7 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
r_46 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_7)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_kernel_automation_automation_name_41922c09(v_8.clone());
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
x_11 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_10.clone(), cp_5.clone());
t_12 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_13 = k_strata_kernel_types_owner_role_01c29659(0u8);
x_14 = k_std_set_has_4580e789_u(t_12, x_11.clone(), t_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_17 = k_std_set_inter_a80d9909_u(t_15, x_11, cp_16.clone());
t_18 = k_std_set_size_906a4d9b(t_17);
t_19 = Big::S(0i64);
x_20 = __nm_beq(t_18, t_19);
t_21 = k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(0u8);
t_22 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_21)) };
t_23 = k_std_set_singleton_448112f6(t_22);
t_24 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_10, cp_5, t_23);
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
t_26 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C1) };
r_42 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_26)) };
} else {
t_27 = ((x_14) ^ (1u8));
t_28 = ((t_27) & (x_20));
if (t_28) != 0 {
t_29 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C2(cp_16)) };
r_41 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_29)) };
} else {
{ let __nm_s = cp_30;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_32 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_31 = __f0.clone();
r_32 = k_strata_types_PrincipalId_eq_f32e258b_u(v_31, v_8.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_32) != 0 {
t_33 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C3) };
r_40 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_33)) };
} else {
t_35 = a0.f_0.clone();
t_36 = cp_34.f_0.clone();
t_37 = (((t_35) > (t_36)) as u8);
if (t_37) != 0 {
t_38 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C4) };
r_39 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_38)) };
} else {
r_39 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C0(v_8)) };
}
r_40 = r_39;
}
r_41 = r_40;
}
r_42 = r_41;
}
r_45 = r_42;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_43 = __f0.clone();
t_44 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
r_45 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_44)) };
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
return r_46;
}

pub fn k_strata_kernel_approvals_decide_893f247b_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Set_a4e5261e, mut a3: Tstd_Option_1e1b3699, mut a4: Tstrata_types_Timestamp, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_22bac7af {
let mut t_0: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut t_1: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut x_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: u8 = 0u8;
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_15: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut t_25: i64 = 0i64;
let mut t_26: i64 = 0i64;
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut r_29: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_30: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_31: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_32: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_kernel_approvals_Refusal = Tstrata_kernel_approvals_Refusal::__nm_zero();
let mut r_35: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
let mut r_36: Tstrata_types_Result_22bac7af = Tstrata_types_Result_22bac7af::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_0 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
r_36 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_0)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_1 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
r_36 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_1)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_kernel_automation_automation_name_41922c09(v_2.clone());
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
x_4 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.clone(), a1.clone());
t_5 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_6 = k_strata_kernel_types_owner_role_01c29659(0u8);
x_7 = k_std_set_has_4580e789_u(t_5, x_4.clone(), t_6);
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = k_std_set_inter_a80d9909_u(t_8, x_4, a2.clone());
t_10 = k_std_set_size_906a4d9b(t_9);
t_11 = Big::S(0i64);
x_12 = __nm_beq(t_10, t_11);
t_13 = k_strata_kernel_approvals_WORKFLOW_APPROVE_20350363(0u8);
t_14 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_13)) };
t_15 = k_std_set_singleton_448112f6(t_14);
t_16 = k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_15);
t_17 = ((t_16) ^ (1u8));
if (t_17) != 0 {
t_18 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C1) };
r_32 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_18)) };
} else {
t_19 = ((x_7) ^ (1u8));
t_20 = ((t_19) & (x_12));
if (t_20) != 0 {
t_21 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C2(a2)) };
r_31 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_21)) };
} else {
{ let __nm_s = a3;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_23 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_22 = __f0.clone();
r_23 = k_strata_types_PrincipalId_eq_f32e258b_u(v_22, v_2.clone());
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
t_24 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C3) };
r_30 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_24)) };
} else {
t_25 = a5.f_0.clone();
t_26 = a4.f_0.clone();
t_27 = (((t_25) > (t_26)) as u8);
if (t_27) != 0 {
t_28 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C4) };
r_29 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_28)) };
} else {
r_29 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C0(v_2)) };
}
r_30 = r_29;
}
r_31 = r_30;
}
r_32 = r_31;
}
r_35 = r_32;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_kernel_approvals_Refusal { v: Arc::new(__nm_Tstrata_kernel_approvals_Refusal::C0) };
r_35 = Tstrata_types_Result_22bac7af { v: Arc::new(__nm_Tstrata_types_Result_22bac7af::C1(t_34)) };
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
return r_36;
}

pub fn k_strata_kernel_approvals_policy_roles_48489d3e(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Tstd_Option_c3522f9c { k_strata_kernel_approvals_policy_roles_48489d3e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c>) };
}

pub fn k_strata_kernel_approvals_policy_roles_48489d3e_l_0(mut cp_2: Tstrata_types_TenantSchema, mut a0: Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c {
let mut t_1: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut x_4: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut v_5: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_7: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_8: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_3 = cp_2.f_6.clone();
x_4 = k_std_map_get_6d22c7d4_u(t_1, t_3, a0);
{ let __nm_s = x_4;
match &*__nm_s.v {
__nm_Tstd_Option_827ff9e5::C0 => {
r_8 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) };
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_5 = __f0.clone();
t_6 = v_5.f_1.clone();
t_7 = k_std_set_singleton_da42c43d(t_6);
r_8 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_approvals_policy_roles_48489d3e_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_PolicyId) -> Tstd_Option_c3522f9c {
let mut t_0: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_c09b7cca = Tstd_Map_c09b7cca::__nm_zero();
let mut x_2: Tstd_Option_827ff9e5 = Tstd_Option_827ff9e5::__nm_zero();
let mut v_3: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_6: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_1 = a0.f_6.clone();
x_2 = k_std_map_get_6d22c7d4_u(t_0, t_1, a1);
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstd_Option_827ff9e5::C0 => {
r_6 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C0) };
}
__nm_Tstd_Option_827ff9e5::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_1.clone();
t_5 = k_std_set_singleton_da42c43d(t_4);
r_6 = Tstd_Option_c3522f9c { v: Arc::new(__nm_Tstd_Option_c3522f9c::C1(t_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

