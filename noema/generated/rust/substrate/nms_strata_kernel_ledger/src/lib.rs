#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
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

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6();
}

fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-configure"));
}

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6() -> Arc<String> { __nm_konst(14546861581064197527u64, "k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6", k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c_k1c73a5e6__nm_init) }

pub fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(mut a0: u8) -> Arc<String> {
return k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5();
}

fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-read"));
}

pub fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5() -> Arc<String> { __nm_konst(17003404882457579319u64, "k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5", k_strata_kernel_ledger_LEDGER_READ_1cd50b6b_k97e1b3c5__nm_init) }

pub fn k_strata_kernel_ledger_holds_d112e576_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerOwner, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>) -> u8 {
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_5 = __f0;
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
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: u8 = 0u8;
let mut r_3: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_4: u8 = 0u8;
let mut r_5: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut r_6: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut r_7: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
x_0 = k_strata_kernel_ledger_policy_bounded_285f5a72_u(a0.clone(), a1.clone());
t_1 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_2 = k_strata_kernel_ledger_holds_d112e576_u(a0, a1.clone(), t_1);
if (t_2) != 0 {
if (x_0) != 0 {
r_3 = k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de();
} else {
r_3 = k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5();
}
r_7 = Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(r_3)) };
} else {
if (x_0) != 0 {
r_6 = k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a();
} else {
t_4 = k_strata_kernel_ledger_policy_owns_9299a1e5_u(a1, a2);
if (t_4) != 0 {
r_5 = k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3();
} else {
r_5 = k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799();
}
r_6 = r_5;
}
r_7 = r_6;
}
return r_7;
}

fn k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3__nm_init() -> Tstrata_types_Result_691c0f6f {
let mut t_0: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
t_0 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) };
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3() -> Tstrata_types_Result_691c0f6f { __nm_konst(14712566402968681144u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3", k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5() -> Tstrata_kernel_ledger_Reach { __nm_konst(868762527646771696u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5", k_strata_kernel_ledger_may_read_98ad4855_u_k0fa64eb5__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799__nm_init() -> Tstrata_types_Result_691c0f6f {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_Check { f_0: Arc::new(String::from("permission:capability:ledger-read")), f_1: 0u8, f_2: Arc::new(String::from("does not hold ledger-read")) };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.ledger.may_read", &mut __t, __v); __t };
t_4 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_5 = Tstrata_types_DomainError { f_0: t_0, f_1: Arc::new(String::from("a read of the ledger needs ledger-read")), f_2: t_3, f_3: t_4 };
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C1(t_5)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799() -> Tstrata_types_Result_691c0f6f { __nm_konst(13586694895114511828u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799", k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de__nm_init() -> Tstrata_kernel_ledger_Reach {
return Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de() -> Tstrata_kernel_ledger_Reach { __nm_konst(6057783843586825752u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de", k_strata_kernel_ledger_may_read_98ad4855_u_k3f59c2de__nm_init) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a__nm_init() -> Tstrata_types_Result_691c0f6f {
let mut t_0: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
t_0 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a() -> Tstrata_types_Result_691c0f6f { __nm_konst(16170728760046858104u64, "k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a", k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a__nm_init) }

