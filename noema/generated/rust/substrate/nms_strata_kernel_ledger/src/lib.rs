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
pub fn __nm_zero() -> Self { __nm_cc3fa6b048eda8521() }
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
return __nm_tca30c7ae9faf9ca8();
}

pub fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(mut a0: u8) -> Arc<String> {
return __nm_tdc42daaf1f22b156();
}

pub fn k_strata_kernel_ledger_holds_d112e576_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Grant;
let mut t_1: Tstd_Set_1aa56dfa;
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_Timestamp, mut a3: Tstrata_types_LedgerOwner, mut a4: Tstrata_types_LedgerUnit, mut a5: Arc<String>) -> u8 {
let mut t_0: Tstd_Option_fa0a2375;
let mut t_1: Tstrata_types_Result_691c0f6f;
let mut r_6: u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a3.clone())) };
t_1 = k_strata_kernel_ledger_may_read_98ad4855_u(a0.clone(), a1.clone(), t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
let mut v_2: Tstrata_kernel_ledger_Reach;
let mut r_4: u8;
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_4 = 1u8;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
let mut t_3: Tstd_Option_fa0a2375;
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
let mut x_0: u8;
let mut t_1: Arc<String>;
let mut t_2: u8;
let mut r_7: Tstrata_types_Result_691c0f6f;
x_0 = k_strata_kernel_ledger_policy_bounded_285f5a72_u(a0.clone(), a1.clone());
t_1 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_2 = k_strata_kernel_ledger_holds_d112e576_u(a0, a1.clone(), t_1);
if (t_2) != 0 {
let mut r_3: Tstrata_kernel_ledger_Reach;
if (x_0) != 0 {
r_3 = __nm_c18a6d211ad9a6ccd();
} else {
r_3 = __nm_cc3fa6b048eda8521();
}
r_7 = Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(r_3)) };
} else {
let mut r_6: Tstrata_types_Result_691c0f6f;
if (x_0) != 0 {
r_6 = k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a();
} else {
let mut t_4: u8;
let mut r_5: Tstrata_types_Result_691c0f6f;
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
let mut t_0: Tstrata_kernel_ledger_Reach;
t_0 = __nm_cc3fa6b048eda8521();
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3() -> Tstrata_types_Result_691c0f6f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3, k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3__nm_init)) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799__nm_init() -> Tstrata_types_Result_691c0f6f {
let mut t_0: Tstrata_types_ErrorKind;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut t_2: Tstrata_types_Check;
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstd_Option_d7d56b19;
let mut t_5: Tstrata_types_DomainError;
t_0 = __nm_c947d714529e2378c();
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = Tstrata_types_Check { f_0: __nm_tca2ef641ba223fdc(), f_1: 0u8, f_2: __nm_t9ff239cd157bafdc() };
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.ledger.may_read", &mut __t, __v); __t };
t_4 = __nm_c7541c5d03b436176();
t_5 = Tstrata_types_DomainError { f_0: t_0, f_1: __nm_t1608cd1bcfd78977(), f_2: t_3, f_3: t_4 };
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C1(t_5)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799() -> Tstrata_types_Result_691c0f6f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799, k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799__nm_init)) }

fn k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a__nm_init() -> Tstrata_types_Result_691c0f6f {
let mut t_0: Tstrata_kernel_ledger_Reach;
t_0 = __nm_c18a6d211ad9a6ccd();
return Tstrata_types_Result_691c0f6f { v: Arc::new(__nm_Tstrata_types_Result_691c0f6f::C0(t_0)) };
}

pub fn k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a() -> Tstrata_types_Result_691c0f6f { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a, k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a__nm_init)) }

struct __nm_Ks {
__nm_c18a6d211ad9a6ccd: std::cell::RefCell<Option<Tstrata_kernel_ledger_Reach>>,
__nm_c7541c5d03b436176: std::cell::RefCell<Option<Tstd_Option_d7d56b19>>,
__nm_c947d714529e2378c: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cc3fa6b048eda8521: std::cell::RefCell<Option<Tstrata_kernel_ledger_Reach>>,
__nm_t1608cd1bcfd78977: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9ff239cd157bafdc: std::cell::RefCell<Option<Arc<String>>>,
__nm_tca2ef641ba223fdc: std::cell::RefCell<Option<Arc<String>>>,
__nm_tca30c7ae9faf9ca8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdc42daaf1f22b156: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3: std::cell::RefCell<Option<Tstrata_types_Result_691c0f6f>>,
k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799: std::cell::RefCell<Option<Tstrata_types_Result_691c0f6f>>,
k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a: std::cell::RefCell<Option<Tstrata_types_Result_691c0f6f>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c18a6d211ad9a6ccd: std::cell::RefCell::new(None), __nm_c7541c5d03b436176: std::cell::RefCell::new(None), __nm_c947d714529e2378c: std::cell::RefCell::new(None), __nm_cc3fa6b048eda8521: std::cell::RefCell::new(None), __nm_t1608cd1bcfd78977: std::cell::RefCell::new(None), __nm_t9ff239cd157bafdc: std::cell::RefCell::new(None), __nm_tca2ef641ba223fdc: std::cell::RefCell::new(None), __nm_tca30c7ae9faf9ca8: std::cell::RefCell::new(None), __nm_tdc42daaf1f22b156: std::cell::RefCell::new(None), k_strata_kernel_ledger_may_read_98ad4855_u_k023389c3: std::cell::RefCell::new(None), k_strata_kernel_ledger_may_read_98ad4855_u_k32b63799: std::cell::RefCell::new(None), k_strata_kernel_ledger_may_read_98ad4855_u_k7ba3f75a: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c18a6d211ad9a6ccd() -> Tstrata_kernel_ledger_Reach { __NM_KS.with(|k| __nm_kget(&k.__nm_c18a6d211ad9a6ccd, || Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) })) }
#[inline]
fn __nm_c7541c5d03b436176() -> Tstd_Option_d7d56b19 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7541c5d03b436176, || Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) })) }
#[inline]
fn __nm_c947d714529e2378c() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c947d714529e2378c, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) })) }
#[inline]
fn __nm_cc3fa6b048eda8521() -> Tstrata_kernel_ledger_Reach { __NM_KS.with(|k| __nm_kget(&k.__nm_cc3fa6b048eda8521, || Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C0) })) }
#[inline]
fn __nm_t1608cd1bcfd78977() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1608cd1bcfd78977, || Arc::new(String::from("a read of the ledger needs ledger-read")))) }
#[inline]
fn __nm_t9ff239cd157bafdc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9ff239cd157bafdc, || Arc::new(String::from("does not hold ledger-read")))) }
#[inline]
fn __nm_tca2ef641ba223fdc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tca2ef641ba223fdc, || Arc::new(String::from("permission:capability:ledger-read")))) }
#[inline]
fn __nm_tca30c7ae9faf9ca8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tca30c7ae9faf9ca8, || Arc::new(String::from("ledger-configure")))) }
#[inline]
fn __nm_tdc42daaf1f22b156() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdc42daaf1f22b156, || Arc::new(String::from("ledger-read")))) }

