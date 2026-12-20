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
use nms_std_char_cyc_5::*;
use nms_std_cmp::*;
use nms_std_eq::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_ledger_policy::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstrata_kernel_ledger_Reach {
C0,
C1,
}
#[derive(Clone)]
pub struct Tstrata_kernel_ledger_Reach { pub v: Arc<__nm_Tstrata_kernel_ledger_Reach> }

impl Tstrata_kernel_ledger_Reach {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_691c0f6f {
C0(Tstrata_kernel_ledger_Reach),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_691c0f6f { pub v: Arc<__nm_Tstrata_types_Result_691c0f6f> }

impl Tstrata_types_Result_691c0f6f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) })) } }
}

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-configure");
}

pub fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-read");
}

pub fn k_strata_kernel_ledger_holds_d112e576_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerOwner, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<str>) -> u8 {
let mut t_0: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_1: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_2: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut r_4: u8 = 0u8;
let mut v_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_6: u8 = 0u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3.clone())) };
t_1 = k_strata_kernel_ledger_may_read_98ad4855_u(a0.clone(), a1.clone(), t_0);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = v_2;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_4 = 1u8;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3)) };
r_4 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(a0, a1, a2, t_3, a4, a5);
}
_ => {
__nm_trap();
}
}
}
r_6 = r_4;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstd_Option_fa0a2375) -> Tstrata_types_Result_691c0f6f {
let mut x_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u8 = 0u8;
let mut r_3: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_4: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_11: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_13: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut r_14: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut r_15: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
x_0 = k_strata_kernel_ledger_policy_bounded_285f5a72_u(a0.clone(), a1.clone());
t_1 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_2 = k_strata_kernel_ledger_holds_d112e576_u(a0, a1.clone(), t_1);
if (t_2) != 0 {
if (x_0) != 0 {
r_3 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
} else {
r_3 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) };
}
r_15 = Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(r_3)) };
} else {
if (x_0) != 0 {
t_4 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
r_14 = Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_4)) };
} else {
t_5 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1, a2);
if (t_5) != 0 {
t_6 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) };
r_13 = Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_6)) };
} else {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_8 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_9 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read"), f_1: 0u8, f_2: Arc::<str>::from("does not hold ledger-read") };
t_10 = { let mut __t = t_8; let __v = t_9; __nm_push("strata.kernel.ledger.may_read", &mut __t, __v); __t };
t_11 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_12 = Tstrata_types_DomainError { f_0: t_7, f_1: Arc::<str>::from("a read of the ledger needs ledger-read"), f_2: t_10, f_3: t_11 };
r_13 = Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C1(t_12)) };
}
r_14 = r_13;
}
r_15 = r_14;
}
return r_15;
}

