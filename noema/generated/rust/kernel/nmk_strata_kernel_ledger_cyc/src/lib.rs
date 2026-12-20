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
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_ledger_policy::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_3b8476c3 {
C0,
C1(Tstrata_kernel_ledger_Posted),
}
#[derive(Clone)]
pub struct Tstd_Option_3b8476c3 { pub v: Arc<__nm_Tstd_Option_3b8476c3> }

impl Tstd_Option_3b8476c3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_32d9ac6b {
pub f_0: Tstrata_kernel_ledger_Anonymised,
pub f_1: Tstrata_types_LedgerState,
}

impl Tstd_Tuple2_32d9ac6b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_32d9ac6b { f_0: Tstrata_kernel_ledger_Anonymised { f_0: 0u64, f_1: 0u64 }, f_1: Tstrata_types_LedgerState { f_0: Tstd_Map_6a04d885 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_928d38c4 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) } } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_ledger_Anonymised {
pub f_0: u64,
pub f_1: u64,
}

impl Tstrata_kernel_ledger_Anonymised {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Anonymised { f_0: 0u64, f_1: 0u64 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_ledger_Limits {
pub f_0: Tstd_Option_960e8fd3,
pub f_1: Tstd_Option_960e8fd3,
pub f_2: Tstd_Option_f4e579db,
pub f_3: u8,
}

impl Tstrata_kernel_ledger_Limits {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Limits { f_0: Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) }, f_1: Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) }, f_2: Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) }, f_3: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_ledger_Posted {
pub f_0: Arc<Vec<Tstrata_types_DeltaOp>>,
pub f_1: Arc<Vec<Tstrata_types_EventBody>>,
pub f_2: Tstrata_types_LedgerPostingResult,
pub f_3: Arc<Vec<Tstrata_types_Check>>,
}

impl Tstrata_kernel_ledger_Posted {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Posted { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Tstrata_types_LedgerPostingResult { f_0: Tstrata_types_LedgerEntry { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: 0u64, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::<str>::from(""), f_4: Arc::<str>::from(""), f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_8: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } }, f_1: Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } }, f_2: 0u8 }, f_3: Arc::new(Vec::new()) } }
}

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
pub struct Tstrata_kernel_ledger_Replay {
pub f_0: i64,
pub f_1: u64,
pub f_2: Tstd_Option_dc91a3d8,
pub f_3: u8,
}

impl Tstrata_kernel_ledger_Replay {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_ledger_Replay { f_0: 0i64, f_1: 0u64, f_2: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_3: 0u8 } }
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

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e2eba7b7 {
C0(Tstrata_kernel_ledger_Posted),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e2eba7b7 { pub v: Arc<__nm_Tstrata_types_Result_e2eba7b7> }

impl Tstrata_types_Result_e2eba7b7 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(Tstrata_kernel_ledger_Posted { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()), f_2: Tstrata_types_LedgerPostingResult { f_0: Tstrata_types_LedgerEntry { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: 0u64, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: Arc::<str>::from(""), f_4: Arc::<str>::from(""), f_5: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_6: Tstrata_types_Timestamp { f_0: 0i64 }, f_7: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_8: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } }, f_1: Tstrata_types_LedgerBalance { f_0: Tstrata_types_LedgerAccountId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_LedgerUnit { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_LedgerAmount { f_0: 0i64 }, f_3: 0u64, f_4: Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) } }, f_2: 0u8 }, f_3: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_edcafb61 {
C0(Tstd_Option_3b8476c3),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_edcafb61 { pub v: Arc<__nm_Tstrata_types_Result_edcafb61> }

impl Tstrata_types_Result_edcafb61 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C0) })) } }
}

pub fn k_strata_kernel_ledger_DAY_MS_ae0986df(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(mut a0: u8) -> u32 {
return 50u32;
}

pub fn k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(mut a0: u8) -> u32 {
return 20u32;
}

pub fn k_strata_kernel_ledger_HOUR_MS_ed349da0(mut a0: u8) -> i64 {
return (3600000u64 as i64);
}

pub fn k_strata_kernel_ledger_LEDGER_CONFIGURE_f4a99f0c(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-configure");
}

pub fn k_strata_kernel_ledger_LEDGER_POST_67b6508e(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-post");
}

pub fn k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger-read");
}

pub fn k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_ledger_PERIODS_00c6ec1a(mut a0: u8) -> Arc<Vec<Tstrata_types_LedgerPeriod>> {
let mut t_0: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_LedgerPeriod>::new());
t_1 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C0) };
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.ledger.PERIODS", &mut __t, __v); __t };
t_3 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C1) };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.ledger.PERIODS", &mut __t, __v); __t };
t_5 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C2) };
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.kernel.ledger.PERIODS", &mut __t, __v); __t };
t_7 = Tstrata_types_LedgerPeriod { v: Arc::new(__nm_Tstrata_types_LedgerPeriod::C3) };
return { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.ledger.PERIODS", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_Reach_eq_a68607cf_u(mut a0: Tstrata_kernel_ledger_Reach, mut a1: Tstrata_kernel_ledger_Reach) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
r_0 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
r_2 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = __nm_beq(x_1, x_3);
if (t_4) != 0 {
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
} else {
r_6 = 0u8;
}
return r_6;
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea(mut a0: Tstrata_kernel_ledger_Replay) -> Arc<dyn Fn(i64) -> Arc<dyn Fn(u64) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: i64| -> Arc<dyn Fn(u64) -> u8> { k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(i64) -> Arc<dyn Fn(u64) -> u8>>) };
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_0(mut cp_12: Tstrata_kernel_ledger_Replay, mut a0: i64) -> Arc<dyn Fn(u64) -> u8> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: u64| -> u8 { k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> u8>) };
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea_l_1(mut cp_2: Tstrata_kernel_ledger_Replay, mut cp_4: i64, mut a0: u64) -> u8 {
let mut t_3: i64 = 0i64;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_9: u64 = 0u64;
let mut r_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
t_3 = cp_2.f_0.clone();
t_5 = (((t_3) == (cp_4)) as u8);
t_6 = cp_2.f_1.clone();
t_7 = (((t_6) == (a0)) as u8);
t_8 = cp_2.f_2.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_10 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_9 = __f0.clone();
r_10 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_11 = ((t_7) & (r_10));
return ((t_5) & (t_11));
}

pub fn k_strata_kernel_ledger_Replay_agrees_7fce23ea_u(mut a0: Tstrata_kernel_ledger_Replay, mut a1: i64, mut a2: u64) -> u8 {
let mut t_0: i64 = 0i64;
let mut t_1: u8 = 0u8;
let mut t_2: u64 = 0u64;
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_5: u64 = 0u64;
let mut r_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = (((t_0) == (a1)) as u8);
t_2 = a0.f_1.clone();
t_3 = (((t_2) == (a2)) as u8);
t_4 = a0.f_2.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_6 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_7 = ((t_3) & (r_6));
return ((t_1) & (t_7));
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452(mut a0: Tstrata_kernel_ledger_Replay) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_LedgerEntry>>| -> Tstrata_kernel_ledger_Replay { k_strata_kernel_ledger_Replay_feed_c7d8f452_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay>) };
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_l_0(mut cp_1: Tstrata_kernel_ledger_Replay, mut a0: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay {
let mut t_2: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut t_3: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: i64 = 0i64;
let mut t_17: u64 = 0u64;
let mut t_18: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_21: i64 = 0i64;
let mut t_22: i64 = 0i64;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut x_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: i64 = 0i64;
let mut t_33: u64 = 0u64;
let mut t_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_35: i64 = 0i64;
let mut t_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_37: u8 = 0u8;
let mut r_38: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut r_39: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut v_40: u64 = 0u64;
let mut r_41: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
t_2 = cp_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ledger.Replay.feed");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
t_7 = t_2.f_2.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
t_8 = t_2.f_1.clone();
t_9 = __nm_bofu(((t_8) as u128));
t_10 = Big::S(1i64);
t_11 = __nm_badd(t_9, t_10);
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_11.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_12 = ((__nm_btos(t_11)) as u64);
t_13 = t_3.f_1.clone();
t_14 = (((t_13) == (x_12)) as u8);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = t_2.f_0.clone();
t_17 = t_2.f_1.clone();
t_18 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_12)) };
t_19 = t_2.f_3.clone();
r_39 = Tstrata_kernel_ledger_Replay { f_0: t_16, f_1: t_17, f_2: t_18, f_3: t_19 };
} else {
t_20 = t_3.f_2.clone();
x_21 = t_20.f_0.clone();
t_22 = t_2.f_0.clone();
t_23 = __nm_bofs(((t_22) as i128));
t_24 = __nm_bofs(((x_21) as i128));
x_25 = __nm_badd(t_23, t_24);
t_26 = Big::S(9223372036854775807i64);
t_27 = __nm_blt(t_26, x_25.clone());
t_28 = __nm_blit("9223372036854775808");
t_29 = __nm_bneg(t_28);
t_30 = __nm_blt(x_25.clone(), t_29);
t_31 = ((t_27) | (t_30));
if (t_31) != 0 {
t_32 = t_2.f_0.clone();
t_33 = t_2.f_1.clone();
t_34 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_12)) };
r_38 = Tstrata_kernel_ledger_Replay { f_0: t_32, f_1: t_33, f_2: t_34, f_3: 1u8 };
} else {
if (((__nm_blt(x_25.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_25.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_35 = ((__nm_btos(x_25)) as i64);
t_36 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_37 = t_2.f_3.clone();
r_38 = Tstrata_kernel_ledger_Replay { f_0: t_35, f_1: x_12, f_2: t_36, f_3: t_37 };
}
r_39 = r_38;
}
r_41 = r_39;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_40 = __f0.clone();
r_41 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_41;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_ledger_Replay_feed_c7d8f452_u(mut a0: Tstrata_kernel_ledger_Replay, mut a1: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_kernel_ledger_Replay {
let mut t_0: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut t_1: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: i64 = 0i64;
let mut t_15: u64 = 0u64;
let mut t_16: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_19: i64 = 0i64;
let mut t_20: i64 = 0i64;
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut x_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: i64 = 0i64;
let mut t_31: u64 = 0u64;
let mut t_32: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_33: i64 = 0i64;
let mut t_34: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_35: u8 = 0u8;
let mut r_36: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut r_37: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
let mut v_38: u64 = 0u64;
let mut r_39: Tstrata_kernel_ledger_Replay = Tstrata_kernel_ledger_Replay::__nm_zero();
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("strata.kernel.ledger.Replay.feed");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
t_5 = t_0.f_2.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
t_6 = t_0.f_1.clone();
t_7 = __nm_bofu(((t_6) as u128));
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_7, t_8);
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_9.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_10 = ((__nm_btos(t_9)) as u64);
t_11 = t_1.f_1.clone();
t_12 = (((t_11) == (x_10)) as u8);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
t_14 = t_0.f_0.clone();
t_15 = t_0.f_1.clone();
t_16 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_10)) };
t_17 = t_0.f_3.clone();
r_37 = Tstrata_kernel_ledger_Replay { f_0: t_14, f_1: t_15, f_2: t_16, f_3: t_17 };
} else {
t_18 = t_1.f_2.clone();
x_19 = t_18.f_0.clone();
t_20 = t_0.f_0.clone();
t_21 = __nm_bofs(((t_20) as i128));
t_22 = __nm_bofs(((x_19) as i128));
x_23 = __nm_badd(t_21, t_22);
t_24 = Big::S(9223372036854775807i64);
t_25 = __nm_blt(t_24, x_23.clone());
t_26 = __nm_blit("9223372036854775808");
t_27 = __nm_bneg(t_26);
t_28 = __nm_blt(x_23.clone(), t_27);
t_29 = ((t_25) | (t_28));
if (t_29) != 0 {
t_30 = t_0.f_0.clone();
t_31 = t_0.f_1.clone();
t_32 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(x_10)) };
r_36 = Tstrata_kernel_ledger_Replay { f_0: t_30, f_1: t_31, f_2: t_32, f_3: 1u8 };
} else {
if (((__nm_blt(x_23.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_23.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.Replay.feed", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_33 = ((__nm_btos(x_23)) as i64);
t_34 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_35 = t_0.f_3.clone();
r_36 = Tstrata_kernel_ledger_Replay { f_0: t_33, f_1: x_10, f_2: t_34, f_3: t_35 };
}
r_37 = r_36;
}
r_39 = r_37;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_38 = __f0.clone();
r_39 = t_0;
}
_ => {
__nm_trap();
}
}
}
t_0 = r_39;
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_strata_kernel_ledger_account_id_baae09fe_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> Tstrata_types_LedgerAccountId {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>);
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>);
let mut t_4: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_5: Tstd_Tuple5_5f6c2af9 = Tstd_Tuple5_5f6c2af9::__nm_zero();
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut x_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut x_12: u8 = 0u8;
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut r_18: Big = Big::default();
let mut x_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut x_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut r_28: Arc<str> = Arc::<str>::from("");
let mut r_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Arc<str> = Arc::<str>::from("");
let mut x_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u64 = 0u64;
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u64 = 0u64;
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: u64 = 0u64;
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: u64 = 0u64;
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: u64 = 0u64;
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut x_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantId_1c4d85bb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Json>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerOwner_9fcaea3f(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Tstrata_types_Json { k_strata_kernel_json_types_LedgerUnit_249374ef(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstrata_types_Json>) };
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_5 = Tstd_Tuple5_5f6c2af9 { f_0: Arc::<str>::from("strata-ledger-account"), f_1: a0, f_2: a1, f_3: a2, f_4: a3 };
t_6 = k_strata_kernel_json_tuple5_781b5de1_u(t_0, t_1, t_2, t_3, t_4, t_5);
x_7 = k_strata_kernel_canon_hash_of_d98d0076(t_6);
t_8 = Big::S(32i64);
x_9 = k_std_str_prefix_chars_8554a0ae_u(x_7, t_8);
t_10 = Big::S(16i64);
t_11 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_11, t_10.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
x_12 = __nm_sbat(&*(x_9.clone()), ((__nm_btos(t_10)) as u64));
x_13 = __nm_bofu(((x_12) as u128));
t_14 = Big::S(57i64);
t_15 = __nm_ble(x_13.clone(), t_14);
if (t_15) != 0 {
t_16 = Big::S(48i64);
r_18 = __nm_bsub(x_13, t_16);
} else {
t_17 = Big::S(87i64);
r_18 = __nm_bsub(x_13, t_17);
}
x_19 = r_18;
t_20 = Big::S(4i64);
x_21 = k_std_int_rem_euclid_cb15806e_u(x_19, t_20);
t_22 = Big::S(0i64);
t_23 = __nm_beq(x_21.clone(), t_22);
if (t_23) != 0 {
r_30 = Arc::<str>::from("8");
} else {
t_24 = Big::S(1i64);
t_25 = __nm_beq(x_21.clone(), t_24);
if (t_25) != 0 {
r_29 = Arc::<str>::from("9");
} else {
t_26 = Big::S(2i64);
t_27 = __nm_beq(x_21, t_26);
if (t_27) != 0 {
r_28 = Arc::<str>::from("a");
} else {
r_28 = Arc::<str>::from("b");
}
r_29 = r_28;
}
r_30 = r_29;
}
x_31 = r_30;
t_32 = Big::S(0i64);
t_33 = Big::S(8i64);
t_34 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), t_32.clone())) | (__nm_blt(__nm_bsub(t_34.clone(), t_32.clone()), t_33.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_35 = (((__nm_btos(t_32.clone())) as u64)).wrapping_add(((__nm_btos(t_33.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_32.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_35)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_36 = __nm_sslice(&*(x_9.clone()), ((__nm_btos(t_32)) as u64), ((__nm_btos(t_33)) as u64));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from("-")));
t_38 = Big::S(8i64);
t_39 = Big::S(4i64);
t_40 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_38.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_38.clone()), t_39.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_41 = (((__nm_btos(t_38.clone())) as u64)).wrapping_add(((__nm_btos(t_39.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_38.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_41)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_42 = __nm_sslice(&*(x_9.clone()), ((__nm_btos(t_38)) as u64), ((__nm_btos(t_39)) as u64));
t_43 = __nm_cat(&*(t_37), &*(t_42));
t_44 = __nm_cat(&*(t_43), &*(Arc::<str>::from("-")));
t_45 = __nm_cat(&*(t_44), &*(Arc::<str>::from("8")));
t_46 = Big::S(13i64);
t_47 = Big::S(3i64);
t_48 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_46.clone(), Big::S(0i64))) | (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(t_48.clone(), t_46.clone())) | (__nm_blt(__nm_bsub(t_48.clone(), t_46.clone()), t_47.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_49 = (((__nm_btos(t_46.clone())) as u64)).wrapping_add(((__nm_btos(t_47.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_46.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_49)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_50 = __nm_sslice(&*(x_9.clone()), ((__nm_btos(t_46)) as u64), ((__nm_btos(t_47)) as u64));
t_51 = __nm_cat(&*(t_45), &*(t_50));
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from("-")));
t_53 = __nm_cat(&*(t_52), &*(x_31));
t_54 = Big::S(17i64);
t_55 = Big::S(3i64);
t_56 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), t_54.clone())) | (__nm_blt(__nm_bsub(t_56.clone(), t_54.clone()), t_55.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_57 = (((__nm_btos(t_54.clone())) as u64)).wrapping_add(((__nm_btos(t_55.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_54.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_57)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_58 = __nm_sslice(&*(x_9.clone()), ((__nm_btos(t_54)) as u64), ((__nm_btos(t_55)) as u64));
t_59 = __nm_cat(&*(t_53), &*(t_58));
t_60 = __nm_cat(&*(t_59), &*(Arc::<str>::from("-")));
t_61 = Big::S(20i64);
t_62 = Big::S(12i64);
t_63 = __nm_bofu(((__nm_sblen(&*(x_9.clone()))) as u128));
if (((__nm_blt(t_61.clone(), Big::S(0i64))) | (((__nm_blt(t_62.clone(), Big::S(0i64))) | (((__nm_blt(t_63.clone(), t_61.clone())) | (__nm_blt(__nm_bsub(t_63.clone(), t_61.clone()), t_62.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_64 = (((__nm_btos(t_61.clone())) as u64)).wrapping_add(((__nm_btos(t_62.clone())) as u64));
if ((((((__nm_sbound(&*(x_9.clone()), ((__nm_btos(t_61.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_9.clone()), t_64)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.account_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_65 = __nm_sslice(&*(x_9), ((__nm_btos(t_61)) as u64), ((__nm_btos(t_62)) as u64));
x_66 = __nm_cat(&*(t_60), &*(t_65));
t_67 = Tstrata_types_Uuid { f_0: x_66 };
return Tstrata_types_LedgerAccountId { f_0: t_67 };
}

pub fn k_strata_kernel_ledger_account_key_30bdee25(mut a0: Tstrata_types_LedgerAccountId) -> Arc<str> {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = a0.f_0.clone();
return t_0.f_0.clone();
}

pub fn k_strata_kernel_ledger_account_limit_3c970318_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> Tstd_Option_93418ad5 {
let mut t_0: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_2: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_3: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_5: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_6: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_12: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_13: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut r_14: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut r_15: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_15 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_2.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_14 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_3 = __f0.clone();
t_4 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.ledger.account_limit");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = v_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_10 = k_strata_kernel_ledger_is_account_limit_446384ee_u(t_6.clone(), a1.clone(), a2.clone(), a3.clone());
if (t_10) != 0 {
r_11 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_6)) };
} else {
r_11 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
r_13 = r_11;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_12 = __f0.clone();
r_13 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_13;
t_7 = (t_7).wrapping_add(1u64);
}
r_14 = t_5;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_ledger_accounts_of_61d914fc(mut a0: Tstrata_types_TenantState) -> Arc<Vec<Tstrata_types_LedgerAccount>> {
let mut t_0: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_2: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_3: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_3 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
r_3 = k_std_map_values_0d00efc3(t_2);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41(mut a0: Tstrata_types_LedgerState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstd_Tuple2_32d9ac6b { k_strata_kernel_ledger_anonymise_f4715a41_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b>) };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_0(mut cp_1: Tstrata_types_LedgerState, mut a0: Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b {
let mut t_2: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut x_3: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_4: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut x_5: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>);
let mut t_16: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_17: Big = Big::default();
let mut x_18: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstd_Tuple2_9239d91d = Tstd_Tuple2_9239d91d::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_30: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_31: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut x_34: Big = Big::default();
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_57: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>);
let mut t_58: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut x_62: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_63: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d> = (Arc::new(|_p0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>);
let mut t_79: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut x_83: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_84: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_85: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_94: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_95: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_96: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut x_97: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_98: u64 = 0u64;
let mut t_99: Tstrata_kernel_ledger_Anonymised = Tstrata_kernel_ledger_Anonymised::__nm_zero();
let mut t_100: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
t_2 = cp_1.f_0.clone();
x_3 = k_std_map_entries_220faf6d(t_2);
t_4 = cp_1.f_1.clone();
x_5 = k_std_map_entries_8d0dbad6(t_4);
t_15 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>) };
t_16 = k_std_array_filter_b97a3bee_u(t_15, x_3.clone());
t_17 = __nm_bofu((((t_16.len() as u64)) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_18 = ((__nm_btos(t_17)) as u64);
t_19 = Big::S(0i64);
t_20 = t_19;
t_22 = 0u64;
t_23 = (x_5.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = x_5[__nm_ix(t_22)].clone();
t_30 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_l_25(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_31 = t_21.f_1.clone();
t_32 = k_std_array_filter_b5f35768_u(t_30, t_31);
t_33 = __nm_bofu((((t_32.len() as u64)) as u128));
t_20 = __nm_badd(t_20, t_33);
t_22 = (t_22).wrapping_add(1u64);
}
x_34 = t_20;
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_57 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { k_strata_kernel_ledger_anonymise_f4715a41_l_36(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>) };
t_58 = Arc::new(Vec::<Tstd_Tuple2_ca22d448>::new());
t_59 = 0u64;
t_60 = (x_3.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
{ let __v = (&*(t_57.clone()))(x_3[__nm_ix(t_59)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_58, __v); }
t_59 = (t_59).wrapping_add(1u64);
}
x_62 = k_std_map_of_entries_bc4067ae_u(t_35, t_58);
t_63 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_78 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { k_strata_kernel_ledger_anonymise_f4715a41_l_64(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>) };
t_79 = Arc::new(Vec::<Tstd_Tuple2_9239d91d>::new());
t_80 = 0u64;
t_81 = (x_5.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
{ let __v = (&*(t_78.clone()))(x_5[__nm_ix(t_80)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_79, __v); }
t_80 = (t_80).wrapping_add(1u64);
}
x_83 = k_std_map_of_entries_ef714055_u(t_63, t_79);
t_84 = cp_1.f_2.clone();
{ let __nm_s = t_84;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_96 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_85 = __f0.clone();
t_94 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_l_86(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_95 = k_std_array_filter_8eab7c17_u(t_94, v_85);
r_96 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(t_95)) };
}
_ => {
__nm_trap();
}
}
}
x_97 = r_96;
if (((__nm_blt(x_34.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_34.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_98 = ((__nm_btos(x_34)) as u64);
t_99 = Tstrata_kernel_ledger_Anonymised { f_0: x_18, f_1: t_98 };
t_100 = Tstrata_types_LedgerState { f_0: x_62, f_1: x_83, f_2: x_97 };
return Tstd_Tuple2_32d9ac6b { f_0: t_99, f_1: t_100 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_25(mut cp_28: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_26: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_29: u8 = 0u8;
t_26 = a0.f_5.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_27 = __f0.clone();
r_29 = k_strata_types_PrincipalId_eq_f32e258b_u(v_27, cp_28);
}
_ => {
__nm_trap();
}
}
}
return r_29;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_36(mut cp_43: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448 {
let mut t_37: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_40: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_41: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_42: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_44: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_45: u8 = 0u8;
let mut r_46: u8 = 0u8;
let mut r_47: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_48: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_49: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_50: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_51: u64 = 0u64;
let mut t_52: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_54: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
t_37 = a0.f_1.clone();
t_38 = a0.f_0.clone();
t_39 = t_37.f_0.clone();
t_40 = t_37.f_1.clone();
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_46 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_41 = __f0.clone();
{ let __nm_s = v_41;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_42 = __f0.clone();
r_45 = k_strata_types_PrincipalId_eq_f32e258b_u(v_42, cp_43);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_44 = __f0.clone();
r_45 = 0u8;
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
if (r_46) != 0 {
r_47 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
} else {
r_47 = t_37.f_1.clone();
}
t_48 = t_37.f_2.clone();
t_49 = t_37.f_3.clone();
t_50 = t_37.f_4.clone();
t_51 = t_37.f_5.clone();
t_52 = t_37.f_6.clone();
t_53 = t_37.f_7.clone();
t_54 = t_37.f_8.clone();
t_55 = t_37.f_9.clone();
t_56 = Tstrata_types_LedgerAccount { f_0: t_39, f_1: r_47, f_2: t_48, f_3: t_49, f_4: t_50, f_5: t_51, f_6: t_52, f_7: t_53, f_8: t_54, f_9: t_55 };
return Tstd_Tuple2_ca22d448 { f_0: t_38, f_1: t_56 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_6(mut cp_11: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> u8 {
let mut t_7: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_9: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
t_7 = a0.f_1.clone();
t_8 = t_7.f_1.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_14 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_9 = __f0.clone();
{ let __nm_s = v_9;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_10 = __f0.clone();
r_13 = k_strata_types_PrincipalId_eq_f32e258b_u(v_10, cp_11);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_12 = __f0.clone();
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_64(mut cp_72: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d {
let mut t_65: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_73: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>);
let mut t_74: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
t_65 = a0.f_1.clone();
t_73 = { let __c0 = cp_72; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { k_strata_kernel_ledger_anonymise_f4715a41_l_66(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>) };
t_74 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_75 = 0u64;
t_76 = (t_65.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
{ let __v = (&*(t_73.clone()))(t_65[__nm_ix(t_75)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_74, __v); }
t_75 = (t_75).wrapping_add(1u64);
}
return Tstd_Tuple2_9239d91d { f_1: t_74, ..a0 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_66(mut cp_69: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry {
let mut t_67: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_68: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_70: u8 = 0u8;
let mut r_71: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
t_67 = a0.f_5.clone();
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_70 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_68 = __f0.clone();
r_70 = k_strata_types_PrincipalId_eq_f32e258b_u(v_68, cp_69);
}
_ => {
__nm_trap();
}
}
}
if (r_70) != 0 {
r_71 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
} else {
r_71 = a0.f_5.clone();
}
return Tstrata_types_LedgerEntry { f_5: r_71, ..a0 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_l_86(mut cp_90: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_87: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_88: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_91: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_92: u8 = 0u8;
let mut r_93: u8 = 0u8;
t_87 = a0.f_1.clone();
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_93 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_88 = __f0.clone();
{ let __nm_s = v_88;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_89 = __f0.clone();
r_92 = k_strata_types_PrincipalId_eq_f32e258b_u(v_89, cp_90);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_91 = __f0.clone();
r_92 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
return ((r_93) ^ (1u8));
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u(mut a0: Tstrata_types_LedgerState, mut a1: Tstrata_types_PrincipalId) -> Tstd_Tuple2_32d9ac6b {
let mut t_0: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut x_1: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut x_3: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>);
let mut t_14: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut x_16: u64 = 0u64;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Tstd_Tuple2_9239d91d = Tstd_Tuple2_9239d91d::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_28: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_29: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut x_32: Big = Big::default();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_55: Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448> = (Arc::new(|_p0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>);
let mut t_56: Arc<Vec<Tstd_Tuple2_ca22d448>> = Arc::new(Vec::new());
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut x_60: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_61: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_76: Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d> = (Arc::new(|_p0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>);
let mut t_77: Arc<Vec<Tstd_Tuple2_9239d91d>> = Arc::new(Vec::new());
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut x_81: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_82: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_83: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_92: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_93: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_94: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut x_95: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_96: u64 = 0u64;
let mut t_97: Tstrata_kernel_ledger_Anonymised = Tstrata_kernel_ledger_Anonymised::__nm_zero();
let mut t_98: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = k_std_map_entries_220faf6d(t_0);
t_2 = a0.f_1.clone();
x_3 = k_std_map_entries_8d0dbad6(t_2);
t_13 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> u8>) };
t_14 = k_std_array_filter_b97a3bee_u(t_13, x_1.clone());
t_15 = __nm_bofu((((t_14.len() as u64)) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_15.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_16 = ((__nm_btos(t_15)) as u64);
t_17 = Big::S(0i64);
t_18 = t_17;
t_20 = 0u64;
t_21 = (x_3.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = x_3[__nm_ix(t_20)].clone();
t_28 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_u_l_23(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_29 = t_19.f_1.clone();
t_30 = k_std_array_filter_b5f35768_u(t_28, t_29);
t_31 = __nm_bofu((((t_30.len() as u64)) as u128));
t_18 = __nm_badd(t_18, t_31);
t_20 = (t_20).wrapping_add(1u64);
}
x_32 = t_18;
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_55 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstd_Tuple2_ca22d448| -> Tstd_Tuple2_ca22d448 { k_strata_kernel_ledger_anonymise_f4715a41_u_l_34(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448>) };
t_56 = Arc::new(Vec::<Tstd_Tuple2_ca22d448>::new());
t_57 = 0u64;
t_58 = (x_1.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
{ let __v = (&*(t_55.clone()))(x_1[__nm_ix(t_57)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_56, __v); }
t_57 = (t_57).wrapping_add(1u64);
}
x_60 = k_std_map_of_entries_bc4067ae_u(t_33, t_56);
t_61 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_76 = { let __c0 = a1.clone(); (Arc::new(move |_a0: Tstd_Tuple2_9239d91d| -> Tstd_Tuple2_9239d91d { k_strata_kernel_ledger_anonymise_f4715a41_u_l_62(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d>) };
t_77 = Arc::new(Vec::<Tstd_Tuple2_9239d91d>::new());
t_78 = 0u64;
t_79 = (x_3.len() as u64);
'l_L_80: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_78) >= (t_79)) as u8)) != 0 {
break 'l_L_80;
} else {
}
{ let __v = (&*(t_76.clone()))(x_3[__nm_ix(t_78)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_77, __v); }
t_78 = (t_78).wrapping_add(1u64);
}
x_81 = k_std_map_of_entries_ef714055_u(t_61, t_77);
t_82 = a0.f_2.clone();
{ let __nm_s = t_82;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_94 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_83 = __f0.clone();
t_92 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_anonymise_f4715a41_u_l_84(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_93 = k_std_array_filter_8eab7c17_u(t_92, v_83);
r_94 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(t_93)) };
}
_ => {
__nm_trap();
}
}
}
x_95 = r_94;
if (((__nm_blt(x_32.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), x_32.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.anonymise", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_96 = ((__nm_btos(x_32)) as u64);
t_97 = Tstrata_kernel_ledger_Anonymised { f_0: x_16, f_1: t_96 };
t_98 = Tstrata_types_LedgerState { f_0: x_60, f_1: x_81, f_2: x_95 };
return Tstd_Tuple2_32d9ac6b { f_0: t_97, f_1: t_98 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_23(mut cp_26: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_24: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_25: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_27: u8 = 0u8;
t_24 = a0.f_5.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_25 = __f0.clone();
r_27 = k_strata_types_PrincipalId_eq_f32e258b_u(v_25, cp_26);
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_34(mut cp_41: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> Tstd_Tuple2_ca22d448 {
let mut t_35: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_38: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_39: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_40: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_42: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_43: u8 = 0u8;
let mut r_44: u8 = 0u8;
let mut r_45: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_46: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_47: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_48: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_51: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_52: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut t_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_54: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
t_35 = a0.f_1.clone();
t_36 = a0.f_0.clone();
t_37 = t_35.f_0.clone();
t_38 = t_35.f_1.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_44 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_39 = __f0.clone();
{ let __nm_s = v_39;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_40 = __f0.clone();
r_43 = k_strata_types_PrincipalId_eq_f32e258b_u(v_40, cp_41);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_42 = __f0.clone();
r_43 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
if (r_44) != 0 {
r_45 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
} else {
r_45 = t_35.f_1.clone();
}
t_46 = t_35.f_2.clone();
t_47 = t_35.f_3.clone();
t_48 = t_35.f_4.clone();
t_49 = t_35.f_5.clone();
t_50 = t_35.f_6.clone();
t_51 = t_35.f_7.clone();
t_52 = t_35.f_8.clone();
t_53 = t_35.f_9.clone();
t_54 = Tstrata_types_LedgerAccount { f_0: t_37, f_1: r_45, f_2: t_46, f_3: t_47, f_4: t_48, f_5: t_49, f_6: t_50, f_7: t_51, f_8: t_52, f_9: t_53 };
return Tstd_Tuple2_ca22d448 { f_0: t_36, f_1: t_54 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_4(mut cp_9: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_ca22d448) -> u8 {
let mut t_5: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_6: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_7: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
t_5 = a0.f_1.clone();
t_6 = t_5.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = v_7;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_8 = __f0.clone();
r_11 = k_strata_types_PrincipalId_eq_f32e258b_u(v_8, cp_9);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_10 = __f0.clone();
r_11 = 0u8;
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
return r_12;
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_62(mut cp_70: Tstrata_types_PrincipalId, mut a0: Tstd_Tuple2_9239d91d) -> Tstd_Tuple2_9239d91d {
let mut t_63: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_71: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>);
let mut t_72: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
t_63 = a0.f_1.clone();
t_71 = { let __c0 = cp_70; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstrata_types_LedgerEntry { k_strata_kernel_ledger_anonymise_f4715a41_u_l_64(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry>) };
t_72 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_73 = 0u64;
t_74 = (t_63.len() as u64);
'l_L_75: loop {
__nm_tick("strata.kernel.ledger.anonymise");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
{ let __v = (&*(t_71.clone()))(t_63[__nm_ix(t_73)].clone()); __nm_push("strata.kernel.ledger.anonymise", &mut t_72, __v); }
t_73 = (t_73).wrapping_add(1u64);
}
return Tstd_Tuple2_9239d91d { f_1: t_72, ..a0 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_64(mut cp_67: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerEntry) -> Tstrata_types_LedgerEntry {
let mut t_65: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_66: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_68: u8 = 0u8;
let mut r_69: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
t_65 = a0.f_5.clone();
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_68 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_66 = __f0.clone();
r_68 = k_strata_types_PrincipalId_eq_f32e258b_u(v_66, cp_67);
}
_ => {
__nm_trap();
}
}
}
if (r_68) != 0 {
r_69 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
} else {
r_69 = a0.f_5.clone();
}
return Tstrata_types_LedgerEntry { f_5: r_69, ..a0 };
}

pub fn k_strata_kernel_ledger_anonymise_f4715a41_u_l_84(mut cp_88: Tstrata_types_PrincipalId, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_85: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_86: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_87: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_89: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_90: u8 = 0u8;
let mut r_91: u8 = 0u8;
t_85 = a0.f_1.clone();
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_91 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_86 = __f0.clone();
{ let __nm_s = v_86;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_87 = __f0.clone();
r_90 = k_strata_types_PrincipalId_eq_f32e258b_u(v_87, cp_88);
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_89 = __f0.clone();
r_90 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
return ((r_91) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_15: u8 = 0u8;
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_25: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_30: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_34: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_38: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_39: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_43: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_47: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_51: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_55: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_59: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_63: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_67: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_71: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_75: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_79: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_83: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_87: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_91: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_95: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_105: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_109: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_113: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_117: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_121: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_125: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut x_126: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_127: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_128: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_129: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut x_130: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
let mut t_131: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_132: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut x_133: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_134: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_135: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_136: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_137: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_138: Arc<str> = Arc::<str>::from("");
let mut v_139: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut r_141: Arc<str> = Arc::<str>::from("");
let mut x_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_144: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut x_145: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_146: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_147: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_148: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_149: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
let mut t_150: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_151: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_152: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_153: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_154: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_155: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_156: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_157: Arc<str> = Arc::<str>::from("");
let mut v_158: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut r_160: Arc<str> = Arc::<str>::from("");
let mut x_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_163: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_164: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut x_165: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_166: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_167: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_168: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_175: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_176: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_177: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>);
let mut x_178: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_179: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_180: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_181: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_182: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_183: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_184: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut v_186: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_187: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut r_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_191: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_192: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_193: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_194: Big = Big::default();
let mut t_195: Big = Big::default();
let mut t_196: u8 = 0u8;
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Arc<str> = Arc::<str>::from("");
let mut r_203: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_204: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_205: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_206: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut x_207: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_208: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_209: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut x_210: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
let mut t_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_214: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_215: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut t_216: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut x_217: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_221: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_222: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_223: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_224: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_225: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_226: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_227: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut x_228: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_229: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_230: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut x_231: Tstd_Option_3b4505b3 = Tstd_Option_3b4505b3::__nm_zero();
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_235: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_236: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_237: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut x_238: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_242: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_243: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_244: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_245: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_246: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_247: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_248: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_249: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_250: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_251: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_252: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_253: Arc<str> = Arc::<str>::from("");
let mut t_259: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut x_260: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_261: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_262: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_263: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_264: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_265: Big = Big::default();
let mut t_266: Big = Big::default();
let mut t_267: u8 = 0u8;
let mut t_268: Arc<str> = Arc::<str>::from("");
let mut t_269: Arc<str> = Arc::<str>::from("");
let mut t_270: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_271: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut t_275: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut r_276: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_277: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_278: Arc<str> = Arc::<str>::from("");
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_281: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut r_282: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut v_283: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_284: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_285: Arc<str> = Arc::<str>::from("");
let mut t_286: Arc<str> = Arc::<str>::from("");
let mut t_287: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_288: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_289: Arc<str> = Arc::<str>::from("");
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_292: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_293: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut t_294: Arc<str> = Arc::<str>::from("");
let mut t_295: Arc<str> = Arc::<str>::from("");
let mut t_296: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_297: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_301: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_302: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_306: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_307: Arc<str> = Arc::<str>::from("");
let mut t_308: Arc<str> = Arc::<str>::from("");
let mut t_309: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_310: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_311: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: Arc<str> = Arc::<str>::from("");
let mut t_314: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_315: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_319: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_320: u8 = 0u8;
let mut t_321: Arc<str> = Arc::<str>::from("");
let mut t_322: Arc<str> = Arc::<str>::from("");
let mut t_323: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_324: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_328: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut t_329: Arc<str> = Arc::<str>::from("");
let mut t_330: Arc<str> = Arc::<str>::from("");
let mut t_331: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_332: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_333: Arc<str> = Arc::<str>::from("");
let mut t_334: Arc<str> = Arc::<str>::from("");
let mut t_335: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_336: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut t_337: Arc<str> = Arc::<str>::from("");
let mut t_338: Arc<str> = Arc::<str>::from("");
let mut t_339: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_340: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut t_341: Arc<str> = Arc::<str>::from("");
let mut t_342: Arc<str> = Arc::<str>::from("");
let mut t_343: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_344: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Arc<str> = Arc::<str>::from("");
let mut t_347: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_348: Arc<str> = Arc::<str>::from("");
let mut t_349: Arc<str> = Arc::<str>::from("");
let mut t_350: Arc<str> = Arc::<str>::from("");
let mut t_351: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_352: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_353: Arc<str> = Arc::<str>::from("");
let mut t_354: Arc<str> = Arc::<str>::from("");
let mut t_355: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_356: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_357: Arc<str> = Arc::<str>::from("");
let mut t_358: Arc<str> = Arc::<str>::from("");
let mut t_359: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_360: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_361: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_362: Arc<str> = Arc::<str>::from("");
let mut t_363: Arc<str> = Arc::<str>::from("");
let mut t_364: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_365: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_369: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_370: Arc<str> = Arc::<str>::from("");
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_373: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_374: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_375: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_376: Arc<str> = Arc::<str>::from("");
let mut t_377: Arc<str> = Arc::<str>::from("");
let mut t_378: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_379: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_380: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_381: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_382: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_383: Arc<str> = Arc::<str>::from("");
let mut t_384: Arc<str> = Arc::<str>::from("");
let mut t_385: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_386: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_387: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_388: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_389: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_390: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_391: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_392: Arc<str> = Arc::<str>::from("");
let mut t_393: Arc<str> = Arc::<str>::from("");
let mut t_394: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_395: Arc<str> = Arc::<str>::from("");
let mut v_396: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Arc<str> = Arc::<str>::from("");
let mut t_403: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_404: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Arc<str> = Arc::<str>::from("");
let mut t_407: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_408: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut t_409: Arc<str> = Arc::<str>::from("");
let mut t_410: Arc<str> = Arc::<str>::from("");
let mut t_411: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_412: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut t_413: Arc<str> = Arc::<str>::from("");
let mut t_414: Arc<str> = Arc::<str>::from("");
let mut t_415: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut v_416: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut t_417: Arc<str> = Arc::<str>::from("");
let mut t_418: Arc<str> = Arc::<str>::from("");
let mut t_419: Tstrata_types_Result_bf59562b = Tstrata_types_Result_bf59562b::__nm_zero();
let mut r_420: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_2));
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_4, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
t_7 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_8 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_7));
t_9 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_8)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_9, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
t_16 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_17 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_16));
t_18 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_17)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_18, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
t_21 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_22 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_21));
t_23 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_22)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_23, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_24 = __f0.clone();
v_25 = __f1.clone();
t_26 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_27 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_26));
t_28 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_27)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_28, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
t_31 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_32 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_31));
t_33 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_32)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_33, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_36 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_35));
t_37 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_36)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_37, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_41 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_40));
t_42 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_41)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_42, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_45 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_44));
t_46 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_45)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_46, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_47 = __f0.clone();
t_48 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_49 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_48));
t_50 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_49)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_50, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_51 = __f0.clone();
t_52 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_53 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_52));
t_54 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_53)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_54, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_55 = __f0.clone();
t_56 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_57 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_56));
t_58 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_57)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_58, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_59 = __f0.clone();
t_60 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_61 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_60));
t_62 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_61)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_62, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_63 = __f0.clone();
t_64 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_65 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_64));
t_66 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_65)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_66, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_67 = __f0.clone();
t_68 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_69 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_68));
t_70 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_69)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_70, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_71 = __f0.clone();
t_72 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_73 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_72));
t_74 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_73)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_74, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_75 = __f0.clone();
t_76 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_77 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_76));
t_78 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_77)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_78, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_79 = __f0.clone();
t_80 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_81 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_80));
t_82 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_81)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_82, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_83 = __f0.clone();
t_84 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_85 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_84));
t_86 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_85)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_86, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_87 = __f0.clone();
t_88 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_89 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_88));
t_90 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_89)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_90, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_91 = __f0.clone();
t_92 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_93 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_92));
t_94 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_93)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_94, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_95 = __f0.clone();
t_96 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_97 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_96));
t_98 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_97)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_98, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
t_101 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_102 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_101));
t_103 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_102)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_103, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_104 = __f0.clone();
v_105 = __f1.clone();
t_106 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_107 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_106));
t_108 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_107)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_108, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_109 = __f0.clone();
t_110 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_111 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_110));
t_112 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_111)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_112, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_113 = __f0.clone();
t_114 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_115 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_114));
t_116 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_115)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_116, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_119 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_118));
t_120 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_119)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_120, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_123 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_122));
t_124 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_123)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_124, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_125 = __f0.clone();
x_126 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_127 = v_125.f_0.clone();
t_128 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_129 = x_126.f_0.clone();
x_130 = k_std_map_get_45faa19e_u(t_128, t_129, x_127.clone());
t_131 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_132 = x_126.f_0.clone();
x_133 = k_std_map_insert_8c89215b_u(t_131, t_132, x_127.clone(), v_125);
t_134 = x_126.f_1.clone();
t_135 = x_126.f_2.clone();
t_136 = Tstrata_types_LedgerDeclarations { f_0: x_133, f_1: t_134, f_2: t_135 };
x_137 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_136);
{ let __nm_s = x_130;
match &*__nm_s.v {
__nm_Tstd_Option_b2aeaf5b::C0 => {
t_138 = x_127.f_0.clone();
r_141 = __nm_cat(&*(Arc::<str>::from("declare ledger unit ")), &*(t_138));
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
v_139 = __f0.clone();
t_140 = x_127.f_0.clone();
r_141 = __nm_cat(&*(Arc::<str>::from("redeclare ledger unit ")), &*(t_140));
}
_ => {
__nm_trap();
}
}
}
x_142 = r_141;
t_143 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(x_142)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_143, f_1: x_137 };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_144 = __f0.clone();
x_145 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_146 = v_144.f_0.clone();
t_147 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_148 = x_145.f_1.clone();
x_149 = k_std_map_get_9b4ae5b4_u(t_147, t_148, x_146.clone());
t_150 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_151 = x_145.f_1.clone();
x_152 = k_std_map_insert_5d476e96_u(t_150, t_151, x_146.clone(), v_144);
t_153 = x_145.f_0.clone();
t_154 = x_145.f_2.clone();
t_155 = Tstrata_types_LedgerDeclarations { f_0: t_153, f_1: x_152, f_2: t_154 };
x_156 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_155);
{ let __nm_s = x_149;
match &*__nm_s.v {
__nm_Tstd_Option_3b4505b3::C0 => {
t_157 = x_146.f_0.clone();
r_160 = __nm_cat(&*(Arc::<str>::from("declare ledger pool ")), &*(t_157));
}
__nm_Tstd_Option_3b4505b3::C1(__f0) => {
v_158 = __f0.clone();
t_159 = x_146.f_0.clone();
r_160 = __nm_cat(&*(Arc::<str>::from("redeclare ledger pool ")), &*(t_159));
}
_ => {
__nm_trap();
}
}
}
x_161 = r_160;
t_162 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(x_161)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_162, f_1: x_156 };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_163 = __f0.clone();
t_164 = v_163.f_1.clone();
{ let __nm_s = t_164;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
x_165 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_166 = x_165.f_2.clone();
t_167 = v_163.f_6.clone();
x_168 = k_strata_kernel_ledger_scope_text_dc8db58d(t_167);
t_174 = { let __c0 = v_163.f_0.clone(); let __c1 = v_163.f_1.clone(); let __c2 = x_168; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_change_83412a87_u_l_169(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_175 = k_std_array_filter_8eab7c17_u(t_174, x_166);
x_176 = { let mut __t = x_175; let __v = v_163.clone(); __nm_push("strata.kernel.ledger.apply_change", &mut __t, __v); __t };
t_177 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { k_strata_types_LedgerLimit_cmp_9a85570c(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>) };
x_178 = k_std_array_sort_3cd471a2_u(t_177, x_176);
t_179 = x_165.f_0.clone();
t_180 = x_165.f_1.clone();
x_181 = Tstrata_types_LedgerDeclarations { f_0: t_179, f_1: t_180, f_2: x_178 };
x_182 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, x_181);
t_183 = v_163.f_1.clone();
{ let __nm_s = t_183;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
t_184 = v_163.f_0.clone();
t_185 = t_184.f_0.clone();
r_189 = __nm_cat(&*(Arc::<str>::from("set the limits of ledger unit ")), &*(t_185));
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_186 = __f0.clone();
t_187 = v_163.f_0.clone();
t_188 = t_187.f_0.clone();
r_189 = __nm_cat(&*(Arc::<str>::from("set the limits of one account of ledger unit ")), &*(t_188));
}
_ => {
__nm_trap();
}
}
}
t_190 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(r_189)) };
r_204 = Tstd_Tuple2_19b4253f { f_0: t_190, f_1: x_182 };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_191 = __f0.clone();
t_192 = Arc::new(Vec::<Arc<str>>::new());
x_193 = k_strata_kernel_ledger_limit_problems_6737f82c_u(a0.clone(), v_163.clone(), t_192);
t_194 = Big::S(0i64);
t_195 = __nm_bofu((((x_193.len() as u64)) as u128));
t_196 = __nm_blt(t_194, t_195);
if (t_196) != 0 {
t_197 = Big::S(0i64);
t_198 = __nm_bofu((((x_193.len() as u64)) as u128));
if (((__nm_blt(t_197.clone(), Big::S(0i64))) | (__nm_ble(t_198, t_197.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.apply_change", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_199 = x_193[__nm_ix(((__nm_btos(t_197)) as u64))].clone();
r_203 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_199)) };
} else {
t_200 = v_163.f_0.clone();
t_201 = t_200.f_0.clone();
t_202 = __nm_cat(&*(Arc::<str>::from("set the limits of one account of ledger unit ")), &*(t_201));
r_203 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_202)) };
}
r_204 = Tstd_Tuple2_19b4253f { f_0: r_203, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_420 = r_204;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_205 = __f0.clone();
{ let __nm_s = v_205;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_206 = __f0.clone();
x_207 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_208 = x_207.f_0.clone();
t_209 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
x_210 = k_std_map_get_45faa19e_u(t_209, x_208.clone(), v_206.clone());
{ let __nm_s = x_210;
match &*__nm_s.v {
__nm_Tstd_Option_b2aeaf5b::C0 => {
t_211 = v_206.f_0.clone();
t_212 = __nm_cat(&*(Arc::<str>::from("no ledger unit ")), &*(t_211));
t_213 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_212)) };
t_214 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, x_207);
r_226 = Tstd_Tuple2_19b4253f { f_0: t_213, f_1: t_214 };
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
v_215 = __f0.clone();
t_216 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
x_217 = k_std_map_remove_6044d2df_u(t_216, x_208, v_206.clone());
t_218 = v_206.f_0.clone();
t_219 = __nm_cat(&*(Arc::<str>::from("remove ledger unit ")), &*(t_218));
t_220 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_219)) };
t_221 = x_207.f_1.clone();
t_222 = x_207.f_2.clone();
t_223 = Tstrata_types_LedgerDeclarations { f_0: x_217, f_1: t_221, f_2: t_222 };
t_224 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_223);
t_225 = k_strata_kernel_ledger_tidy_0aa49ba2(t_224);
r_226 = Tstd_Tuple2_19b4253f { f_0: t_220, f_1: t_225 };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_226;
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_227 = __f0.clone();
x_228 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_229 = x_228.f_1.clone();
t_230 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
x_231 = k_std_map_get_9b4ae5b4_u(t_230, x_229.clone(), v_227.clone());
{ let __nm_s = x_231;
match &*__nm_s.v {
__nm_Tstd_Option_3b4505b3::C0 => {
t_232 = v_227.f_0.clone();
t_233 = __nm_cat(&*(Arc::<str>::from("no ledger pool ")), &*(t_232));
t_234 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_233)) };
t_235 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, x_228);
r_247 = Tstd_Tuple2_19b4253f { f_0: t_234, f_1: t_235 };
}
__nm_Tstd_Option_3b4505b3::C1(__f0) => {
v_236 = __f0.clone();
t_237 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
x_238 = k_std_map_remove_5a2e0fe2_u(t_237, x_229, v_227.clone());
t_239 = v_227.f_0.clone();
t_240 = __nm_cat(&*(Arc::<str>::from("remove ledger pool ")), &*(t_239));
t_241 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_240)) };
t_242 = x_228.f_0.clone();
t_243 = x_228.f_2.clone();
t_244 = Tstrata_types_LedgerDeclarations { f_0: t_242, f_1: x_238, f_2: t_243 };
t_245 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_244);
t_246 = k_strata_kernel_ledger_tidy_0aa49ba2(t_245);
r_247 = Tstd_Tuple2_19b4253f { f_0: t_241, f_1: t_246 };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_247;
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_248 = __f0.clone();
v_249 = __f1.clone();
v_250 = __f2.clone();
{ let __nm_s = v_249.clone();
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
x_251 = k_strata_kernel_ledger_declarations_mut_fb42078c(a0.clone());
x_252 = x_251.f_2.clone();
x_253 = k_strata_kernel_ledger_scope_text_dc8db58d(v_250);
t_259 = { let __c0 = v_248.clone(); let __c1 = v_249; let __c2 = x_253; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_apply_change_83412a87_u_l_254(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
x_260 = k_std_array_filter_8eab7c17_u(t_259, x_252.clone());
t_261 = x_251.f_0.clone();
t_262 = x_251.f_1.clone();
t_263 = Tstrata_types_LedgerDeclarations { f_0: t_261, f_1: t_262, f_2: x_260.clone() };
x_264 = k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(a0, t_263);
t_265 = __nm_bofu((((x_260.len() as u64)) as u128));
t_266 = __nm_bofu((((x_252.len() as u64)) as u128));
t_267 = __nm_beq(t_265, t_266);
if (t_267) != 0 {
t_268 = v_248.f_0.clone();
t_269 = __nm_cat(&*(Arc::<str>::from("no such limit of ledger unit ")), &*(t_268));
t_270 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_269)) };
t_271 = k_strata_kernel_ledger_tidy_0aa49ba2(x_264);
r_276 = Tstd_Tuple2_19b4253f { f_0: t_270, f_1: t_271 };
} else {
t_272 = v_248.f_0.clone();
t_273 = __nm_cat(&*(Arc::<str>::from("remove a limit of ledger unit ")), &*(t_272));
t_274 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_273)) };
t_275 = k_strata_kernel_ledger_tidy_0aa49ba2(x_264);
r_276 = Tstd_Tuple2_19b4253f { f_0: t_274, f_1: t_275 };
}
r_281 = r_276;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_277 = __f0.clone();
t_278 = v_248.f_0.clone();
t_279 = __nm_cat(&*(Arc::<str>::from("remove a limit of one account of ledger unit ")), &*(t_278));
t_280 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_279)) };
r_281 = Tstd_Tuple2_19b4253f { f_0: t_280, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_281;
}
_ => {
__nm_trap();
}
}
}
r_420 = r_282;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_283 = __f0.clone();
v_284 = __f1.clone();
t_285 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_286 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_285));
t_287 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_286)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_287, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_288 = __f0.clone();
t_289 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_290 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_289));
t_291 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_290)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_291, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_292 = __f0.clone();
v_293 = __f1.clone();
t_294 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_295 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_294));
t_296 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_295)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_296, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_297 = __f0.clone();
t_298 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_299 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_298));
t_300 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_299)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_300, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_301 = __f0.clone();
v_302 = __f1.clone();
t_303 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_304 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_303));
t_305 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_304)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_305, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_306 = __f0.clone();
t_307 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_308 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_307));
t_309 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_308)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_309, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_310 = __f0.clone();
v_311 = __f1.clone();
t_312 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_313 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_312));
t_314 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_313)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_314, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_315 = __f0.clone();
t_316 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_317 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_316));
t_318 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_317)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_318, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_319 = __f0.clone();
v_320 = __f1.clone();
t_321 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_322 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_321));
t_323 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_322)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_323, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_324 = __f0.clone();
t_325 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_326 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_325));
t_327 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_326)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_327, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_328 = __f0.clone();
t_329 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_330 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_329));
t_331 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_330)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_331, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_332 = __f0.clone();
t_333 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_334 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_333));
t_335 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_334)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_335, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_336 = __f0.clone();
t_337 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_338 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_337));
t_339 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_338)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_339, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_340 = __f0.clone();
t_341 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_342 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_341));
t_343 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_342)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_343, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_344 = __f0.clone();
t_345 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_346 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_345));
t_347 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_346)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_347, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_348 = __f0.clone();
t_349 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_350 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_349));
t_351 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_350)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_351, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_352 = __f0.clone();
t_353 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_354 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_353));
t_355 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_354)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_355, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_356 = __f0.clone();
t_357 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_358 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_357));
t_359 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_358)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_359, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_360 = __f0.clone();
v_361 = __f1.clone();
t_362 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_363 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_362));
t_364 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_363)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_364, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_365 = __f0.clone();
t_366 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_367 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_366));
t_368 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_367)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_368, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_369 = __f0.clone();
t_370 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_371 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_370));
t_372 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_371)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_372, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_373 = __f0.clone();
v_374 = __f1.clone();
v_375 = __f2.clone();
t_376 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_377 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_376));
t_378 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_377)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_378, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_379 = __f0.clone();
v_380 = __f1.clone();
v_381 = __f2.clone();
v_382 = __f3.clone();
t_383 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_384 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_383));
t_385 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_384)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_385, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_386 = __f0.clone();
v_387 = __f1.clone();
v_388 = __f2.clone();
v_389 = __f3.clone();
v_390 = __f4.clone();
v_391 = __f5.clone();
t_392 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_393 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_392));
t_394 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_393)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_394, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_395 = __f0.clone();
v_396 = __f1.clone();
t_397 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_398 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_397));
t_399 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_398)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_399, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_400 = __f0.clone();
t_401 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_402 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_401));
t_403 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_402)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_403, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_404 = __f0.clone();
t_405 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_406 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_405));
t_407 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_406)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_407, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_408 = __f0.clone();
t_409 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_410 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_409));
t_411 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_410)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_411, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_412 = __f0.clone();
t_413 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_414 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_413));
t_415 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_414)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_415, f_1: a0 };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_416 = __f0.clone();
t_417 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_418 = __nm_cat(&*(Arc::<str>::from("not a ledger change: ")), &*(t_417));
t_419 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_418)) };
r_420 = Tstd_Tuple2_19b4253f { f_0: t_419, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_420;
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_l_169(mut cp_170: Tstrata_types_LedgerUnit, mut cp_171: Tstd_Option_fa0a2375, mut cp_172: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_173: u8 = 0u8;
t_173 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_170, cp_171, cp_172);
return ((t_173) ^ (1u8));
}

pub fn k_strata_kernel_ledger_apply_change_83412a87_u_l_254(mut cp_255: Tstrata_types_LedgerUnit, mut cp_256: Tstd_Option_fa0a2375, mut cp_257: Arc<str>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_258: u8 = 0u8;
t_258 = k_strata_kernel_ledger_same_limit_6a2fc594_u(a0, cp_255, cp_256, cp_257);
return ((t_258) ^ (1u8));
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>> { k_strata_kernel_ledger_balance_needs_54d19970_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>>) };
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_l_0(mut cp_12: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = cp_12; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_ledger_balance_needs_54d19970_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_l_1(mut cp_10: Tstrata_types_TenantId, mut cp_11: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_balance_needs_54d19970_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_l_2(mut cp_4: Tstrata_types_TenantId, mut cp_5: Tstrata_types_LedgerOwner, mut cp_6: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_3: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_8: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_3 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_7 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_4, cp_5, cp_6, a0);
t_8 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_7)) };
t_9 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_8)) };
return { let mut __t = t_3; let __v = t_9; __nm_push("strata.kernel.ledger.balance_needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_balance_needs_54d19970_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_2: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_3: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_1 = k_strata_kernel_ledger_account_id_baae09fe_u(a0, a1, a2, a3);
t_2 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_1)) };
t_3 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_2)) };
return { let mut __t = t_0; let __v = t_3; __nm_push("strata.kernel.ledger.balance_needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_balance_of_39f03729(mut a0: Tstrata_types_LedgerAccount) -> Tstrata_types_LedgerBalance {
let mut t_0: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_1: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_2: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_8: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a0.f_2.clone();
t_2 = a0.f_4.clone();
t_3 = a0.f_5.clone();
t_4 = a0.f_3.clone();
t_5 = t_4.f_0.clone();
t_6 = __nm_seq(&*(t_5), &*(Arc::<str>::from("")));
if (t_6) != 0 {
r_8 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
} else {
t_7 = a0.f_3.clone();
r_8 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_7)) };
}
return Tstrata_types_LedgerBalance { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: r_8 };
}

pub fn k_strata_kernel_ledger_civil_month_40a95737(mut a0: i64) -> Tstd_Tuple2_ebe226a8 {
let mut x_0: i64 = 0i64;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut x_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut x_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
let mut x_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut t_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut x_19: i64 = 0i64;
let mut t_20: i64 = 0i64;
let mut t_21: i64 = 0i64;
let mut x_22: i64 = 0i64;
let mut t_23: u8 = 0u8;
let mut r_24: i64 = 0i64;
let mut x_25: i64 = 0i64;
let mut t_26: i64 = 0i64;
let mut t_27: i64 = 0i64;
let mut t_28: u8 = 0u8;
let mut r_29: i64 = 0i64;
let mut x_30: i64 = 0i64;
x_0 = (a0).wrapping_add((719468u64 as i64));
t_1 = __nm_bofs(((x_0) as i128));
t_2 = Big::S(146097i64);
t_3 = k_std_int_div_euclid_e279a2e8_u(t_1, t_2);
if (((__nm_blt(t_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_3.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_4 = ((__nm_btos(t_3)) as i64);
t_5 = (x_4).wrapping_mul((146097u64 as i64));
x_6 = (x_0).wrapping_sub(t_5);
if (((((1460u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_6) == ((9223372036854775808u64 as i64))) as u8)) & (((((1460u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_7 = ((x_6) / ((1460u64 as i64)));
t_8 = (x_6).wrapping_sub(t_7);
if (((((36524u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_6) == ((9223372036854775808u64 as i64))) as u8)) & (((((36524u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_9 = ((x_6) / ((36524u64 as i64)));
t_10 = (t_8).wrapping_add(t_9);
if (((((146096u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_6) == ((9223372036854775808u64 as i64))) as u8)) & (((((146096u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_11 = ((x_6) / ((146096u64 as i64)));
t_12 = (t_10).wrapping_sub(t_11);
if (((((365u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((365u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_13 = ((t_12) / ((365u64 as i64)));
t_14 = ((365u64 as i64)).wrapping_mul(x_13);
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_13) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_15 = ((x_13) / ((4u64 as i64)));
t_16 = (t_14).wrapping_add(t_15);
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_13) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_17 = ((x_13) / ((100u64 as i64)));
t_18 = (t_16).wrapping_sub(t_17);
x_19 = (x_6).wrapping_sub(t_18);
t_20 = ((5u64 as i64)).wrapping_mul(x_19);
t_21 = (t_20).wrapping_add((2u64 as i64));
if (((((153u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_21) == ((9223372036854775808u64 as i64))) as u8)) & (((((153u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.civil_month", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_22 = ((t_21) / ((153u64 as i64)));
t_23 = (((x_22) < ((10u64 as i64))) as u8);
if (t_23) != 0 {
r_24 = (x_22).wrapping_add((3u64 as i64));
} else {
r_24 = (x_22).wrapping_sub((9u64 as i64));
}
x_25 = r_24;
t_26 = (x_4).wrapping_mul((400u64 as i64));
t_27 = (x_13).wrapping_add(t_26);
t_28 = (((x_25) <= ((2u64 as i64))) as u8);
if (t_28) != 0 {
r_29 = (1u64 as i64);
} else {
r_29 = (0u64 as i64);
}
x_30 = (t_27).wrapping_add(r_29);
return Tstd_Tuple2_ebe226a8 { f_0: x_30, f_1: x_25 };
}

pub fn k_strata_kernel_ledger_credits_in_7f81ee2b_u(mut a0: Tstrata_types_LedgerAccount, mut a1: Tstrata_types_LedgerPeriod, mut a2: Tstrata_types_Timestamp) -> u64 {
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut t_3: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut t_4: Tstrata_types_LedgerPeriodTotal = Tstrata_types_LedgerPeriodTotal::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut v_14: Tstrata_types_LedgerPeriodTotal = Tstrata_types_LedgerPeriodTotal::__nm_zero();
let mut r_15: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut x_16: Tstd_Option_3589c90e = Tstd_Option_3589c90e::__nm_zero();
let mut v_17: Tstrata_types_LedgerPeriodTotal = Tstrata_types_LedgerPeriodTotal::__nm_zero();
let mut r_18: u64 = 0u64;
x_0 = k_strata_kernel_ledger_period_start_7e1c52fb_u(a1.clone(), a2);
t_1 = a0.f_7.clone();
t_2 = Tstd_Option_3589c90e { v: Arc::new(__nm_Tstd_Option_3589c90e::C0) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger.credits_in");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3589c90e::C0 => {
t_8 = t_4.f_0.clone();
t_9 = k_strata_types_LedgerPeriod_eq_0b0b606c_u(t_8, a1.clone());
t_10 = t_4.f_1.clone();
t_11 = k_strata_types_Timestamp_eq_9e38908b_u(t_10, x_0.clone());
t_12 = ((t_9) & (t_11));
if (t_12) != 0 {
r_13 = Tstd_Option_3589c90e { v: Arc::new(__nm_Tstd_Option_3589c90e::C1(t_4)) };
} else {
r_13 = Tstd_Option_3589c90e { v: Arc::new(__nm_Tstd_Option_3589c90e::C0) };
}
r_15 = r_13;
}
__nm_Tstd_Option_3589c90e::C1(__f0) => {
v_14 = __f0.clone();
r_15 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_15;
t_5 = (t_5).wrapping_add(1u64);
}
x_16 = t_3;
{ let __nm_s = x_16;
match &*__nm_s.v {
__nm_Tstd_Option_3589c90e::C0 => {
r_18 = 0u64;
}
__nm_Tstd_Option_3589c90e::C1(__f0) => {
v_17 = __f0.clone();
r_18 = v_17.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_ledger_days_from_civil_6236a38d_u(mut a0: i64, mut a1: i64, mut a2: i64) -> i64 {
let mut t_0: u8 = 0u8;
let mut r_1: i64 = 0i64;
let mut x_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut x_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut x_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut x_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut x_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: i64 = 0i64;
let mut t_18: i64 = 0i64;
let mut t_19: i64 = 0i64;
let mut t_20: i64 = 0i64;
let mut x_21: i64 = 0i64;
let mut t_22: i64 = 0i64;
let mut t_23: i64 = 0i64;
t_0 = (((a1) <= ((2u64 as i64))) as u8);
if (t_0) != 0 {
r_1 = (a0).wrapping_sub((1u64 as i64));
} else {
r_1 = a0;
}
x_2 = r_1;
t_3 = __nm_bofs(((x_2) as i128));
t_4 = Big::S(400i64);
t_5 = k_std_int_div_euclid_e279a2e8_u(t_3, t_4);
if (((__nm_blt(t_5.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_5.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_6 = ((__nm_btos(t_5)) as i64);
t_7 = (x_6).wrapping_mul((400u64 as i64));
x_8 = (x_2).wrapping_sub(t_7);
t_9 = (a1).wrapping_add((9u64 as i64));
if (((((12u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_9) == ((9223372036854775808u64 as i64))) as u8)) & (((((12u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
x_10 = ((t_9) % ((12u64 as i64)));
t_11 = ((153u64 as i64)).wrapping_mul(x_10);
t_12 = (t_11).wrapping_add((2u64 as i64));
if (((((5u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((t_12) == ((9223372036854775808u64 as i64))) as u8)) & (((((5u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_13 = ((t_12) / ((5u64 as i64)));
t_14 = (t_13).wrapping_add(a2);
x_15 = (t_14).wrapping_sub((1u64 as i64));
t_16 = (x_8).wrapping_mul((365u64 as i64));
if (((((4u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((4u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_17 = ((x_8) / ((4u64 as i64)));
t_18 = (t_16).wrapping_add(t_17);
if (((((100u64 as i64)) == ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("division by zero")));
} else {
}
if ((((((x_8) == ((9223372036854775808u64 as i64))) as u8)) & (((((100u64 as i64)) == ((18446744073709551615u64 as i64))) as u8)))) != 0 {
__nm_fail("strata.kernel.ledger.days_from_civil", &*(Arc::<str>::from("signed division overflow")));
} else {
}
t_19 = ((x_8) / ((100u64 as i64)));
t_20 = (t_18).wrapping_sub(t_19);
x_21 = (t_20).wrapping_add(x_15);
t_22 = (x_6).wrapping_mul((146097u64 as i64));
t_23 = (t_22).wrapping_add(x_21);
return (t_23).wrapping_sub((719468u64 as i64));
}

pub fn k_strata_kernel_ledger_declarations_91c22ab5(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_LedgerDeclarations {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_1: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_2: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut v_4: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut r_5: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_1 = k_std_map_empty_51f5c724();
t_2 = k_std_map_empty_80467b7b();
t_3 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
r_5 = Tstrata_types_LedgerDeclarations { f_0: t_1, f_1: t_2, f_2: t_3 };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_4 = __f0.clone();
r_5 = v_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_ledger_declarations_mut_fb42078c(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_LedgerDeclarations {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_1: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_2: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut v_4: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut r_5: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_1 = k_std_map_empty_51f5c724();
t_2 = k_std_map_empty_80467b7b();
t_3 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
r_5 = Tstrata_types_LedgerDeclarations { f_0: t_1, f_1: t_2, f_2: t_3 };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_4 = __f0.clone();
r_5 = v_4;
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_ledger_declarations_mut_pu_1cdf62a5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerDeclarations) -> Tstrata_types_TenantSchema {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
t_0 = Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C1(a1)) };
return Tstrata_types_TenantSchema { f_15: t_0, ..a0 };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>> { k_strata_kernel_ledger_entries_needs_f369df3b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_0(mut cp_34: Tstrata_types_TenantId, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>> {
return { let __c0 = cp_34; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> { k_strata_kernel_ledger_entries_needs_f369df3b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_1(mut cp_32: Tstrata_types_TenantId, mut cp_33: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> {
return { let __c0 = cp_32; let __c1 = cp_33; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> { k_strata_kernel_ledger_entries_needs_f369df3b_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_2(mut cp_29: Tstrata_types_TenantId, mut cp_30: Tstrata_types_LedgerOwner, mut cp_31: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> {
return { let __c0 = cp_29; let __c1 = cp_30; let __c2 = cp_31; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_dc91a3d8| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> { k_strata_kernel_ledger_entries_needs_f369df3b_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_3(mut cp_25: Tstrata_types_TenantId, mut cp_26: Tstrata_types_LedgerOwner, mut cp_27: Tstrata_types_LedgerUnit, mut cp_28: Arc<str>, mut a0: Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> {
return { let __c0 = cp_25; let __c1 = cp_26; let __c2 = cp_27; let __c3 = cp_28; let __c4 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Tstrata_types_Result_2444e8aa { k_strata_kernel_ledger_entries_needs_f369df3b_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>) };
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_l_4(mut cp_9: Tstrata_types_TenantId, mut cp_10: Tstrata_types_LedgerOwner, mut cp_11: Tstrata_types_LedgerUnit, mut cp_12: Arc<str>, mut cp_19: Tstd_Option_dc91a3d8, mut a0: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_5: u32 = 0u32;
let mut t_6: u32 = 0u32;
let mut t_7: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_8: u32 = 0u32;
let mut x_13: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_14: u32 = 0u32;
let mut t_15: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_17: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_21: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
t_5 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_6 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_7 = k_strata_kernel_ledger_page_d6bef7f7_u(a0, t_5, t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_8 = __f0.clone();
x_13 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_9, cp_10, cp_11, cp_12);
x_14 = (v_8).wrapping_add(1u32);
t_15 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_16 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_13.clone())) };
t_17 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_16)) };
t_18 = { let mut __t = t_15; let __v = t_17; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
t_20 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_13, cp_19, x_14)) };
t_21 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_20)) };
t_22 = { let mut __t = t_18; let __v = t_21; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
r_24 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_22)) };
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_23 = __f0.clone();
r_24 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
return r_24;
}

pub fn k_strata_kernel_ledger_entries_needs_f369df3b_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>, mut a4: Tstd_Option_dc91a3d8, mut a5: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_0: u32 = 0u32;
let mut t_1: u32 = 0u32;
let mut t_2: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_3: u32 = 0u32;
let mut x_4: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_5: u32 = 0u32;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_8: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_10: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_11: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_13: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_14: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
t_0 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_1 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_2 = k_strata_kernel_ledger_page_d6bef7f7_u(a5, t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_3 = __f0.clone();
x_4 = k_strata_kernel_ledger_account_id_baae09fe_u(a0, a1, a2, a3);
x_5 = (v_3).wrapping_add(1u32);
t_6 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_7 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_4.clone())) };
t_8 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_7)) };
t_9 = { let mut __t = t_6; let __v = t_8; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
t_10 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_4, a4, x_5)) };
t_11 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_10)) };
t_12 = { let mut __t = t_9; let __v = t_11; __nm_push("strata.kernel.ledger.entries_needs", &mut __t, __v); __t };
r_14 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_12)) };
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_13 = __f0.clone();
r_14 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccountId| -> Arc<Vec<Tstrata_types_LedgerEntry>> { k_strata_kernel_ledger_entries_of_8fb5aec8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>>>) };
}

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>> {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_4: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_4 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
r_4 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_3, a0);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_entries_of_8fb5aec8_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>> {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_2: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_2 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(mut a0: u8) -> u32 {
return 100u32;
}

pub fn k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("expiry:");
}

pub fn k_strata_kernel_ledger_expiry_HOUR_MS_77d697b1(mut a0: u8) -> i64 {
return (3600000u64 as i64);
}

pub fn k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(mut a0: u8) -> Big {
return Big::S(36i64);
}

pub fn k_strata_kernel_ledger_expiry_apply_entry_6c429075_u(mut a0: Arc<Vec<Tstrata_types_LedgerBucket>>, mut a1: i64, mut a2: i64, mut a3: Tstrata_types_Timestamp, mut a4: Tstrata_types_LedgerExpiry) -> Arc<Vec<Tstrata_types_LedgerBucket>> {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u64 = 0u64;
let mut r_3: u64 = 0u64;
let mut x_4: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: u64 = 0u64;
let mut x_8: u64 = 0u64;
let mut x_9: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut x_10: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_f7675355 = Tstd_Tuple2_f7675355::__nm_zero();
let mut t_13: Tstd_Tuple2_f7675355 = Tstd_Tuple2_f7675355::__nm_zero();
let mut t_14: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_25: u64 = 0u64;
let mut x_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_28: u8 = 0u8;
let mut r_29: u64 = 0u64;
let mut t_30: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_32: u8 = 0u8;
let mut t_33: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_35: Tstd_Tuple2_f7675355 = Tstd_Tuple2_f7675355::__nm_zero();
let mut x_36: Tstd_Tuple2_f7675355 = Tstd_Tuple2_f7675355::__nm_zero();
let mut x_37: u8 = 0u8;
let mut x_38: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut x_40: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_53: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_54: i64 = 0i64;
let mut t_55: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_56: i64 = 0i64;
let mut t_57: u8 = 0u8;
let mut t_58: Big = Big::default();
let mut r_59: Big = Big::default();
let mut x_60: Big = Big::default();
let mut x_61: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_62: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_63: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_64: u8 = 0u8;
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut x_70: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut x_76: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut x_79: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_80: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut x_83: u64 = 0u64;
let mut t_84: u64 = 0u64;
let mut t_85: u8 = 0u8;
let mut r_86: u64 = 0u64;
let mut x_87: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_88: Big = Big::default();
let mut t_89: Big = Big::default();
let mut r_90: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_91: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_92: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_93: u64 = 0u64;
let mut x_94: u64 = 0u64;
let mut t_95: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_96: Tstd_Tuple2_216024bc = Tstd_Tuple2_216024bc::__nm_zero();
let mut t_97: Tstd_Tuple2_216024bc = Tstd_Tuple2_216024bc::__nm_zero();
let mut t_98: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_99: u64 = 0u64;
let mut t_100: u64 = 0u64;
let mut t_102: u64 = 0u64;
let mut t_103: u64 = 0u64;
let mut t_104: u8 = 0u8;
let mut r_105: u64 = 0u64;
let mut x_106: u64 = 0u64;
let mut t_107: u64 = 0u64;
let mut x_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut x_110: u64 = 0u64;
let mut t_111: u8 = 0u8;
let mut t_112: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_113: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_114: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut r_115: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut x_116: Tstd_Tuple2_216024bc = Tstd_Tuple2_216024bc::__nm_zero();
let mut r_117: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
t_0 = ((((0u64 as i64)) < (a2)) as u8);
if (t_0) != 0 {
t_1 = (((a1) < ((0u64 as i64))) as u8);
if (t_1) != 0 {
t_2 = ((a1) as u64);
r_3 = (0u64).wrapping_sub(t_2);
} else {
r_3 = 0u64;
}
x_4 = r_3;
x_5 = ((a2) as u64);
t_6 = (((x_5) < (x_4)) as u8);
if (t_6) != 0 {
r_7 = 0u64;
} else {
r_7 = (x_5).wrapping_sub(x_4);
}
x_8 = r_7;
x_9 = a4.f_0.clone();
x_10 = k_strata_kernel_ledger_period_start_7e1c52fb_u(x_9, a3);
t_11 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
t_12 = Tstd_Tuple2_f7675355 { f_0: 0u8, f_1: t_11 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (a0.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = a0[__nm_ix(t_15)].clone();
t_18 = t_13.f_0.clone();
t_19 = ((t_18) ^ (1u8));
t_20 = t_14.f_0.clone();
t_21 = k_strata_types_Timestamp_eq_9e38908b_u(t_20, x_10.clone());
t_22 = ((t_19) & (t_21));
if (t_22) != 0 {
t_23 = t_13.f_1.clone();
t_24 = t_14.f_0.clone();
t_25 = t_14.f_1.clone();
x_26 = (t_25).wrapping_add(x_8);
t_27 = t_14.f_1.clone();
t_28 = (((x_26) < (t_27)) as u8);
if (t_28) != 0 {
r_29 = 18446744073709551615u64;
} else {
r_29 = x_26;
}
t_30 = Tstrata_types_LedgerBucket { f_0: t_24, f_1: r_29 };
t_31 = { let mut __t = t_23; let __v = t_30; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
r_35 = Tstd_Tuple2_f7675355 { f_0: 1u8, f_1: t_31 };
} else {
t_32 = t_13.f_0.clone();
t_33 = t_13.f_1.clone();
t_34 = { let mut __t = t_33; let __v = t_14; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
r_35 = Tstd_Tuple2_f7675355 { f_0: t_32, f_1: t_34 };
}
t_13 = r_35;
t_15 = (t_15).wrapping_add(1u64);
}
x_36 = t_13;
x_37 = x_36.f_0.clone();
x_38 = x_36.f_1.clone();
t_39 = Tstrata_types_LedgerBucket { f_0: x_10, f_1: x_8 };
x_40 = { let mut __t = a0.clone(); let __v = t_39; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
t_41 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
t_42 = t_41;
t_44 = 0u64;
t_45 = (x_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = x_40[__nm_ix(t_44)].clone();
t_47 = Big::S(0i64);
t_48 = t_47;
t_50 = 0u64;
t_51 = (t_42.len() as u64);
'l_L_52: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
t_49 = t_42[__nm_ix(t_50)].clone();
t_53 = t_49.f_0.clone();
t_54 = t_53.f_0.clone();
t_55 = t_43.f_0.clone();
t_56 = t_55.f_0.clone();
t_57 = (((t_54) <= (t_56)) as u8);
if (t_57) != 0 {
t_58 = Big::S(1i64);
r_59 = __nm_badd(t_48, t_58);
} else {
r_59 = t_48;
}
t_48 = r_59;
t_50 = (t_50).wrapping_add(1u64);
}
x_60 = t_48;
t_42 = k_std_array_insert_at_5de97f91_u(t_42, x_60, t_43);
t_44 = (t_44).wrapping_add(1u64);
}
x_61 = t_42;
if (x_37) != 0 {
r_62 = x_38;
} else {
r_62 = x_61;
}
x_63 = r_62;
t_64 = (((0u64) < (x_8)) as u8);
if (t_64) != 0 {
t_65 = k_strata_kernel_ledger_expiry_MAX_BUCKETS_5c62d3f0(0u8);
t_66 = __nm_bofu((((x_63.len() as u64)) as u128));
t_67 = __nm_blt(t_65, t_66);
if (t_67) != 0 {
t_68 = Big::S(0i64);
t_69 = __nm_bofu((((x_63.len() as u64)) as u128));
if (((__nm_blt(t_68.clone(), Big::S(0i64))) | (__nm_ble(t_69, t_68.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_70 = x_63[__nm_ix(((__nm_btos(t_68)) as u64))].clone();
t_71 = Big::S(1i64);
t_72 = __nm_bofu((((x_63.len() as u64)) as u128));
t_73 = Big::S(1i64);
t_74 = __nm_bsub(t_72, t_73);
t_75 = __nm_bofu((((x_63.len() as u64)) as u128));
if (((__nm_blt(t_71.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), t_71.clone())) | (__nm_blt(__nm_bsub(t_75.clone(), t_71.clone()), t_74.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_76 = __nm_arr_slice("strata.kernel.ledger_expiry.apply_entry", x_63, ((__nm_btos(t_71)) as u64), ((__nm_btos(t_74)) as u64));
t_77 = Big::S(0i64);
t_78 = __nm_bofu((((x_76.len() as u64)) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (__nm_ble(t_78, t_77.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_79 = x_76[__nm_ix(((__nm_btos(t_77)) as u64))].clone();
t_80 = x_79.f_0.clone();
t_81 = x_79.f_1.clone();
t_82 = x_70.f_1.clone();
x_83 = (t_81).wrapping_add(t_82);
t_84 = x_79.f_1.clone();
t_85 = (((x_83) < (t_84)) as u8);
if (t_85) != 0 {
r_86 = 18446744073709551615u64;
} else {
r_86 = x_83;
}
x_87 = Tstrata_types_LedgerBucket { f_0: t_80, f_1: r_86 };
t_88 = Big::S(0i64);
t_89 = __nm_bofu((((x_76.len() as u64)) as u128));
if (((__nm_blt(t_88.clone(), Big::S(0i64))) | (__nm_ble(t_89, t_88.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.apply_entry", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_90 = { let mut __t = x_76; let __i = __nm_ix(((__nm_btos(t_88)) as u64)); let __v = x_87; __nm_set("strata.kernel.ledger_expiry.apply_entry", &mut __t, __i, __v); __t };
} else {
r_90 = x_63;
}
r_91 = r_90;
} else {
r_91 = a0;
}
x_92 = r_91;
r_117 = x_92;
} else {
t_93 = ((a2) as u64);
x_94 = (0u64).wrapping_sub(t_93);
t_95 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
t_96 = Tstd_Tuple2_216024bc { f_0: x_94, f_1: t_95 };
t_97 = t_96;
t_99 = 0u64;
t_100 = (a0.len() as u64);
'l_L_101: loop {
__nm_tick("strata.kernel.ledger_expiry.apply_entry");
if ((((t_99) >= (t_100)) as u8)) != 0 {
break 'l_L_101;
} else {
}
t_98 = a0[__nm_ix(t_99)].clone();
t_102 = t_97.f_0.clone();
t_103 = t_98.f_1.clone();
t_104 = (((t_102) < (t_103)) as u8);
if (t_104) != 0 {
r_105 = t_97.f_0.clone();
} else {
r_105 = t_98.f_1.clone();
}
x_106 = r_105;
t_107 = t_98.f_1.clone();
x_108 = (t_107).wrapping_sub(x_106);
t_109 = t_97.f_0.clone();
x_110 = (t_109).wrapping_sub(x_106);
t_111 = (((0u64) < (x_108)) as u8);
if (t_111) != 0 {
t_112 = t_97.f_1.clone();
t_113 = t_98.f_0.clone();
t_114 = Tstrata_types_LedgerBucket { f_0: t_113, f_1: x_108 };
r_115 = { let mut __t = t_112; let __v = t_114; __nm_push("strata.kernel.ledger_expiry.apply_entry", &mut __t, __v); __t };
} else {
r_115 = t_97.f_1.clone();
}
t_97 = Tstd_Tuple2_216024bc { f_0: x_110, f_1: r_115 };
t_99 = (t_99).wrapping_add(1u64);
}
x_116 = t_97;
r_117 = x_116.f_1.clone();
}
return r_117;
}

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(mut a0: Arc<Vec<Tstrata_types_LedgerAccount>>, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstrata_types_Timestamp, mut a3: Big) -> Arc<Vec<Tstrata_types_LedgerAccount>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut r_14: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut r_15: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut r_16: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_20: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Tstd_Tuple2_4b7f28fd = Tstd_Tuple2_4b7f28fd::__nm_zero();
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_31: i64 = 0i64;
let mut t_32: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_33: i64 = 0i64;
let mut t_34: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut x_35: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_36: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut x_37: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_41: u8 = 0u8;
let mut r_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut r_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut x_47: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_48: Big = Big::default();
let mut t_49: u8 = 0u8;
let mut r_50: Big = Big::default();
let mut x_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut x_54: Arc<Vec<Tstd_Tuple2_4b7f28fd>> = Arc::new(Vec::new());
let mut t_56: Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount> = (Arc::new(|_p0: Tstd_Tuple2_4b7f28fd| -> Tstrata_types_LedgerAccount { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount>);
let mut t_57: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_58: u64 = 0u64;
let mut t_59: u64 = 0u64;
t_0 = Arc::new(Vec::<Tstd_Tuple2_4b7f28fd>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = t_2.f_2.clone();
t_7 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_6, a1.clone());
if (t_7) != 0 {
t_8 = k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(t_2.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_15 = t_1;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = a2.f_0.clone();
t_12 = (((t_10) <= (t_11)) as u8);
if (t_12) != 0 {
t_13 = Tstd_Tuple2_4b7f28fd { f_0: t_2, f_1: v_9 };
r_14 = { let mut __t = t_1; let __v = t_13; __nm_push("strata.kernel.ledger_expiry.due_accounts", &mut __t, __v); __t };
} else {
r_14 = t_1;
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
} else {
r_16 = t_1;
}
t_1 = r_16;
t_3 = (t_3).wrapping_add(1u64);
}
x_17 = t_1;
t_18 = Arc::new(Vec::<Tstd_Tuple2_4b7f28fd>::new());
t_19 = t_18;
t_21 = 0u64;
t_22 = (x_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = x_17[__nm_ix(t_21)].clone();
t_24 = Big::S(0i64);
t_25 = t_24;
t_27 = 0u64;
t_28 = (t_19.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = t_19[__nm_ix(t_27)].clone();
t_30 = t_26.f_1.clone();
x_31 = t_30.f_0.clone();
t_32 = t_20.f_1.clone();
x_33 = t_32.f_0.clone();
t_34 = t_26.f_0.clone();
x_35 = t_34.f_0.clone();
t_36 = t_20.f_0.clone();
x_37 = t_36.f_0.clone();
t_38 = (((x_31) < (x_33)) as u8);
if (t_38) != 0 {
r_43 = 1u8;
} else {
t_39 = (((x_33) < (x_31)) as u8);
if (t_39) != 0 {
r_42 = 0u8;
} else {
t_40 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(x_35, x_37);
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_41 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_41 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_41 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
r_43 = r_42;
}
if (r_43) != 0 {
t_44 = Big::S(1i64);
r_45 = __nm_badd(t_25, t_44);
} else {
r_45 = t_25;
}
t_25 = r_45;
t_27 = (t_27).wrapping_add(1u64);
}
x_46 = t_25;
t_19 = k_std_array_insert_at_b818da3b_u(t_19, x_46, t_20);
t_21 = (t_21).wrapping_add(1u64);
}
x_47 = t_19;
t_48 = __nm_bofu((((x_47.len() as u64)) as u128));
t_49 = __nm_blt(a3.clone(), t_48);
if (t_49) != 0 {
r_50 = a3;
} else {
r_50 = __nm_bofu((((x_47.len() as u64)) as u128));
}
x_51 = r_50;
t_52 = Big::S(0i64);
t_53 = __nm_bofu((((x_47.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(x_51.clone(), Big::S(0i64))) | (((__nm_blt(t_53.clone(), t_52.clone())) | (__nm_blt(__nm_bsub(t_53.clone(), t_52.clone()), x_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.due_accounts", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_54 = __nm_arr_slice("strata.kernel.ledger_expiry.due_accounts", x_47, ((__nm_btos(t_52)) as u64), ((__nm_btos(x_51)) as u64));
t_56 = { (Arc::new(move |_a0: Tstd_Tuple2_4b7f28fd| -> Tstrata_types_LedgerAccount { k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_l_55(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount>) };
t_57 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_58 = 0u64;
t_59 = (x_54.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.ledger_expiry.due_accounts");
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
{ let __v = (&*(t_56.clone()))(x_54[__nm_ix(t_58)].clone()); __nm_push("strata.kernel.ledger_expiry.due_accounts", &mut t_57, __v); }
t_58 = (t_58).wrapping_add(1u64);
}
return t_57;
}

pub fn k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u_l_55(mut a0: Tstd_Tuple2_4b7f28fd) -> Tstrata_types_LedgerAccount {
return a0.f_0.clone();
}

pub fn k_strata_kernel_ledger_expiry_expiry_of_37085838_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerUnit) -> Tstd_Option_28ed1865 {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_4: Tstd_Option_b2aeaf5b = Tstd_Option_b2aeaf5b::__nm_zero();
let mut v_5: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut r_6: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut r_7: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_7 = Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C0) };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_3 = v_1.f_0.clone();
t_4 = k_std_map_get_45faa19e_u(t_2, t_3, a1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_b2aeaf5b::C0 => {
r_6 = Tstd_Option_28ed1865 { v: Arc::new(__nm_Tstd_Option_28ed1865::C0) };
}
__nm_Tstd_Option_b2aeaf5b::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5.f_2.clone();
}
_ => {
__nm_trap();
}
}
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_ledger_expiry_header_bucke_48b95898(mut a0: Arc<Vec<Tstrata_types_LedgerBucket>>) -> Tstd_Option_3b775134 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut r_3: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
r_3 = Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C0) };
} else {
r_3 = Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C1(a0)) };
}
return r_3;
}

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2(mut a0: Tstrata_types_LedgerExpiry) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Timestamp> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Timestamp { k_strata_kernel_ledger_expiry_life_end_697901f2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Timestamp>) };
}

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2_l_0(mut cp_1: Tstrata_types_LedgerExpiry, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_2: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_3: u32 = 0u32;
let mut t_4: i64 = 0i64;
t_2 = cp_1.f_0.clone();
t_3 = cp_1.f_1.clone();
t_4 = ((t_3) as i64);
return k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(t_2, a0, t_4);
}

pub fn k_strata_kernel_ledger_expiry_life_end_697901f2_u(mut a0: Tstrata_types_LedgerExpiry, mut a1: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_1: u32 = 0u32;
let mut t_2: i64 = 0i64;
t_0 = a0.f_0.clone();
t_1 = a0.f_1.clone();
t_2 = ((t_1) as i64);
return k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(t_0, a1, t_2);
}

pub fn k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: i64 = 0i64;
let mut t_2: u32 = 0u32;
let mut t_3: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_4: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_1 = a1.f_0.clone();
t_2 = k_strata_kernel_ledger_expiry_EXPIRY_BATCH_6413affb(0u8);
t_3 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C8(a0, t_1, t_2)) };
t_4 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_3)) };
return { let mut __t = t_0; let __v = t_4; __nm_push("strata.kernel.ledger_expiry.needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_expiry_oldest_bucke_c6073de5(mut a0: Tstrata_types_LedgerAccount) -> Tstd_Option_b2614e51 {
let mut t_0: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_1: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_types_LedgerBucket = Tstrata_types_LedgerBucket::__nm_zero();
let mut t_8: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_9: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut r_10: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
t_0 = a0.f_8.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_3b775134::C0 => {
r_10 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_1 = __f0.clone();
t_2 = __nm_bofu((((v_1.len() as u64)) as u128));
t_3 = Big::S(0i64);
t_4 = __nm_beq(t_2, t_3);
if (t_4) != 0 {
r_9 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
} else {
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((v_1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (__nm_ble(t_6, t_5.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.oldest_bucket", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = v_1[__nm_ix(((__nm_btos(t_5)) as u64))].clone();
t_8 = t_7.f_0.clone();
r_9 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_8)) };
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_kernel_ledger_expiry_shift_period_5284a5ca_u(mut a0: Tstrata_types_LedgerPeriod, mut a1: Tstrata_types_Timestamp, mut a2: i64) -> Tstrata_types_Timestamp {
let mut t_0: i64 = 0i64;
let mut t_1: i64 = 0i64;
let mut t_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
let mut t_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
let mut t_14: Big = Big::default();
let mut t_15: i64 = 0i64;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut x_18: i64 = 0i64;
let mut x_19: Tstd_Tuple2_ebe226a8 = Tstd_Tuple2_ebe226a8::__nm_zero();
let mut t_20: i64 = 0i64;
let mut t_21: i64 = 0i64;
let mut t_22: i64 = 0i64;
let mut t_23: i64 = 0i64;
let mut t_24: i64 = 0i64;
let mut x_25: i64 = 0i64;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut x_29: i64 = 0i64;
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: i64 = 0i64;
let mut x_34: i64 = 0i64;
let mut t_35: i64 = 0i64;
let mut t_36: i64 = 0i64;
let mut t_37: i64 = 0i64;
let mut r_38: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
t_0 = a1.f_0.clone();
t_1 = k_strata_kernel_ledger_expiry_HOUR_MS_77d697b1(0u8);
t_2 = (a2).wrapping_mul(t_1);
t_3 = (t_0).wrapping_add(t_2);
r_38 = Tstrata_types_Timestamp { f_0: t_3 };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
t_4 = a1.f_0.clone();
t_5 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_6 = (a2).wrapping_mul(t_5);
t_7 = (t_4).wrapping_add(t_6);
r_38 = Tstrata_types_Timestamp { f_0: t_7 };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
t_8 = a1.f_0.clone();
t_9 = (a2).wrapping_mul((7u64 as i64));
t_10 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_11 = (t_9).wrapping_mul(t_10);
t_12 = (t_8).wrapping_add(t_11);
r_38 = Tstrata_types_Timestamp { f_0: t_12 };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
t_13 = a1.f_0.clone();
t_14 = __nm_bofs(((t_13) as i128));
t_15 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_16 = __nm_bofs(((t_15) as i128));
t_17 = k_std_int_div_euclid_e279a2e8_u(t_14, t_16);
if (((__nm_blt(t_17.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.shift_periods", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_18 = ((__nm_btos(t_17)) as i64);
x_19 = k_strata_kernel_ledger_civil_month_40a95737(x_18);
t_20 = x_19.f_0.clone();
t_21 = (t_20).wrapping_mul((12u64 as i64));
t_22 = x_19.f_1.clone();
t_23 = (t_22).wrapping_sub((1u64 as i64));
t_24 = (t_21).wrapping_add(t_23);
x_25 = (t_24).wrapping_add(a2);
t_26 = __nm_bofs(((x_25) as i128));
t_27 = Big::S(12i64);
t_28 = k_std_int_div_euclid_e279a2e8_u(t_26, t_27);
if (((__nm_blt(t_28.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_28.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.shift_periods", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_29 = ((__nm_btos(t_28)) as i64);
t_30 = __nm_bofs(((x_25) as i128));
t_31 = Big::S(12i64);
t_32 = k_std_int_rem_euclid_cb15806e_u(t_30, t_31);
if (((__nm_blt(t_32.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_32.clone())))) != 0 {
__nm_fail("strata.kernel.ledger_expiry.shift_periods", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_33 = ((__nm_btos(t_32)) as i64);
x_34 = (t_33).wrapping_add((1u64 as i64));
t_35 = k_strata_kernel_ledger_days_from_civil_6236a38d_u(x_29, x_34, (1u64 as i64));
t_36 = k_strata_kernel_ledger_expiry_DAY_MS_a3a82c84(0u8);
t_37 = (t_35).wrapping_mul(t_36);
r_38 = Tstrata_types_Timestamp { f_0: t_37 };
}
_ => {
__nm_trap();
}
}
}
return r_38;
}

pub fn k_strata_kernel_ledger_header_1054e0dd_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
let mut t_0: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_5 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = v_1.f_0.clone();
t_4 = k_strata_kernel_ledger_account_key_30bdee25(a1);
r_5 = k_std_map_get_e55d82a7_u(t_2, t_3, t_4);
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_kernel_ledger_header_of_0af356f5(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccountId| -> Tstd_Option_ddb9eb7d { k_strata_kernel_ledger_header_of_0af356f5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d>) };
}

pub fn k_strata_kernel_ledger_header_of_0af356f5_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_4: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_4 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
r_4 = k_strata_kernel_ledger_header_1054e0dd_u(v_3, a0);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_header_of_0af356f5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerAccountId) -> Tstd_Option_ddb9eb7d {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_2: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_2 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_kernel_ledger_header_1054e0dd_u(v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_ledger_holds_d112e576_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_ledger_intent_needs_b95cc166(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_LedgerPostingRequest>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_intent_needs_b95cc166_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_intent_needs_b95cc166_l_0(mut cp_7: Tstrata_types_TenantId, mut a0: Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut x_9: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_11: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_1 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_2 = t_1;
t_4 = 0u64;
t_5 = (a0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.ledger.intent_needs");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = a0[__nm_ix(t_4)].clone();
t_8 = k_strata_kernel_ledger_posting_needs_ea575041_u(cp_7.clone(), t_3);
t_2 = k_std_array_concat_9cd32787_u(t_2, t_8);
t_4 = (t_4).wrapping_add(1u64);
}
x_9 = t_2;
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = k_std_set_of_array_e6506419_u(t_10, x_9);
return k_std_set_elements_51b64cf8(t_11);
}

pub fn k_strata_kernel_ledger_intent_needs_b95cc166_u(mut a0: Tstrata_types_TenantId, mut a1: Arc<Vec<Tstrata_types_LedgerPostingRequest>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerPostingRequest = Tstrata_types_LedgerPostingRequest::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_8: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_9: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.intent_needs");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = k_strata_kernel_ledger_posting_needs_ea575041_u(a0.clone(), t_2);
t_1 = k_std_array_concat_9cd32787_u(t_1, t_6);
t_3 = (t_3).wrapping_add(1u64);
}
x_7 = t_1;
t_8 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_9 = k_std_set_of_array_e6506419_u(t_8, x_7);
return k_std_set_elements_51b64cf8(t_9);
}

pub fn k_strata_kernel_ledger_is_account_limit_446384ee_u(mut a0: Tstrata_types_LedgerLimit, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_3: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_4: u8 = 0u8;
let mut t_5: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_0, a2);
t_2 = a0.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_3 = __f0.clone();
r_4 = k_strata_types_LedgerOwner_eq_b29c5b6e_u(v_3, a1);
}
_ => {
__nm_trap();
}
}
}
t_5 = a0.f_6.clone();
t_6 = k_strata_kernel_ledger_scope_text_dc8db58d(t_5);
t_7 = __nm_seq(&*(t_6), &*(a3));
t_8 = ((r_4) & (t_7));
return ((t_1) & (t_8));
}

pub fn k_strata_kernel_ledger_limit_problems_6737f82c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerLimit, mut a2: Arc<Vec<Arc<str>>>) -> Arc<Vec<Arc<str>>> {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_13: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_26: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_27: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_37: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_39: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_41: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut r_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_52: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_55: Big = Big::default();
let mut t_56: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Big = Big::default();
let mut t_59: u8 = 0u8;
let mut t_60: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_61: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Big = Big::default();
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut r_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_72: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_73: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_74: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_75: i64 = 0i64;
let mut t_76: i64 = 0i64;
let mut t_77: u8 = 0u8;
let mut t_78: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: i64 = 0i64;
let mut t_84: Big = Big::default();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: i64 = 0i64;
let mut t_89: Big = Big::default();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut r_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_97: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_98: i64 = 0i64;
let mut t_99: Big = Big::default();
let mut t_100: i64 = 0i64;
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: u8 = 0u8;
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: i64 = 0i64;
let mut t_110: Big = Big::default();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut r_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_116: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_117: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_118: i64 = 0i64;
let mut t_119: Big = Big::default();
let mut t_120: i64 = 0i64;
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: u8 = 0u8;
let mut t_124: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_125: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: i64 = 0i64;
let mut t_130: Big = Big::default();
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut r_134: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_135: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_136: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_138: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_139: u64 = 0u64;
let mut r_140: u8 = 0u8;
let mut t_141: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut v_142: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_143: u8 = 0u8;
let mut t_144: u8 = 0u8;
let mut t_145: u8 = 0u8;
let mut t_146: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_147: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut r_151: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_152: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_153: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_154: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_155: u8 = 0u8;
let mut t_156: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_157: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_158: u8 = 0u8;
let mut t_159: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_160: u64 = 0u64;
let mut r_161: u8 = 0u8;
let mut t_162: u8 = 0u8;
let mut t_163: u8 = 0u8;
let mut t_164: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_165: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut r_169: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_170: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_171: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_172: u8 = 0u8;
let mut r_173: u8 = 0u8;
let mut t_174: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_175: u64 = 0u64;
let mut r_176: u8 = 0u8;
let mut t_177: u8 = 0u8;
let mut t_178: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_179: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Arc<str> = Arc::<str>::from("");
let mut r_183: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_184: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_1 = Arc::new(Vec::<Arc<str>>::new());
t_2 = a1.f_0.clone();
t_3 = t_2.f_0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(": unknown ledger unit ")));
t_6 = a1.f_0.clone();
t_7 = t_6.f_0.clone();
t_8 = __nm_cat(&*(t_5), &*(t_7));
t_9 = { let mut __t = t_1; let __v = t_8; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
r_184 = k_std_array_concat_2da9cacc_u(a2, t_9);
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_12 = v_10.f_0.clone();
t_13 = a1.f_0.clone();
t_14 = k_std_map_has_cccebae6_u(t_11, t_12, t_13);
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = Arc::new(Vec::<Arc<str>>::new());
t_17 = a1.f_0.clone();
t_18 = t_17.f_0.clone();
t_19 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(": unknown ledger unit ")));
t_21 = a1.f_0.clone();
t_22 = t_21.f_0.clone();
t_23 = __nm_cat(&*(t_20), &*(t_22));
r_24 = { let mut __t = t_16; let __v = t_23; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_24 = Arc::new(Vec::<Arc<str>>::new());
}
t_25 = k_std_array_concat_2da9cacc_u(a2, r_24);
t_26 = a1.f_1.clone();
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
t_27 = a1.f_6.clone();
t_28 = k_strata_kernel_ledger_scope_text_dc8db58d(t_27);
t_29 = __nm_seq(&*(t_28), &*(Arc::<str>::from("")));
t_30 = ((t_29) ^ (1u8));
if (t_30) != 0 {
t_31 = Arc::new(Vec::<Arc<str>>::new());
t_32 = a1.f_0.clone();
t_33 = t_32.f_0.clone();
t_34 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_33));
t_35 = __nm_cat(&*(t_34), &*(Arc::<str>::from(": a limit of a unit names no scope")));
r_36 = { let mut __t = t_31; let __v = t_35; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_36 = Arc::new(Vec::<Arc<str>>::new());
}
r_53 = r_36;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_37 = __f0.clone();
{ let __nm_s = v_37;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_38 = __f0.clone();
r_52 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_39 = __f0.clone();
t_40 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_41 = v_10.f_1.clone();
t_42 = k_std_map_has_b0354769_u(t_40, t_41, v_39.clone());
t_43 = ((t_42) ^ (1u8));
if (t_43) != 0 {
t_44 = Arc::new(Vec::<Arc<str>>::new());
t_45 = a1.f_0.clone();
t_46 = t_45.f_0.clone();
t_47 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_46));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(": unknown ledger pool ")));
t_49 = v_39.f_0.clone();
t_50 = __nm_cat(&*(t_48), &*(t_49));
r_51 = { let mut __t = t_44; let __v = t_50; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_51 = Arc::new(Vec::<Arc<str>>::new());
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
t_54 = k_std_array_concat_2da9cacc_u(t_25, r_53);
t_55 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_56 = a1.f_6.clone();
t_57 = k_strata_kernel_ledger_scope_text_dc8db58d(t_56);
t_58 = __nm_bofu(((__nm_sblen(&*(t_57))) as u128));
t_59 = __nm_blt(t_55, t_58);
if (t_59) != 0 {
t_60 = Arc::new(Vec::<Arc<str>>::new());
t_61 = a1.f_0.clone();
t_62 = t_61.f_0.clone();
t_63 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(": a scope is at most ")));
t_65 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_66 = __nm_bdec(t_65);
t_67 = __nm_cat(&*(t_64), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(" bytes")));
r_69 = { let mut __t = t_60; let __v = t_68; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_69 = Arc::new(Vec::<Arc<str>>::new());
}
t_70 = k_std_array_concat_2da9cacc_u(t_54, r_69);
t_71 = a1.f_2.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_94 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_72 = __f0.clone();
t_73 = a1.f_3.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_93 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_74 = __f0.clone();
t_75 = v_74.f_0.clone();
t_76 = v_72.f_0.clone();
t_77 = (((t_75) < (t_76)) as u8);
if (t_77) != 0 {
t_78 = Arc::new(Vec::<Arc<str>>::new());
t_79 = a1.f_0.clone();
t_80 = t_79.f_0.clone();
t_81 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from(": the floor ")));
t_83 = v_72.f_0.clone();
t_84 = __nm_bofs(((t_83) as i128));
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(&*(t_82), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(" is above the cap ")));
t_88 = v_74.f_0.clone();
t_89 = __nm_bofs(((t_88) as i128));
t_90 = __nm_bdec(t_89);
t_91 = __nm_cat(&*(t_87), &*(t_90));
r_92 = { let mut __t = t_78; let __v = t_91; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_92 = Arc::new(Vec::<Arc<str>>::new());
}
r_93 = r_92;
}
_ => {
__nm_trap();
}
}
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
t_95 = k_std_array_concat_2da9cacc_u(t_70, r_94);
t_96 = a1.f_2.clone();
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_115 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_97 = __f0.clone();
t_98 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_99 = __nm_bofs(((t_98) as i128));
t_100 = v_97.f_0.clone();
t_101 = __nm_bofs(((t_100) as i128));
t_102 = k_std_int_abs_033b994f(t_101);
t_103 = __nm_blt(t_99, t_102);
if (t_103) != 0 {
t_104 = Arc::new(Vec::<Arc<str>>::new());
t_105 = a1.f_0.clone();
t_106 = t_105.f_0.clone();
t_107 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(": ")));
t_109 = v_97.f_0.clone();
t_110 = __nm_bofs(((t_109) as i128));
t_111 = __nm_bdec(t_110);
t_112 = __nm_cat(&*(t_108), &*(t_111));
t_113 = __nm_cat(&*(t_112), &*(Arc::<str>::from(" is outside the range of an amount")));
r_114 = { let mut __t = t_104; let __v = t_113; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_114 = Arc::new(Vec::<Arc<str>>::new());
}
r_115 = r_114;
}
_ => {
__nm_trap();
}
}
}
t_116 = a1.f_3.clone();
{ let __nm_s = t_116;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_135 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_117 = __f0.clone();
t_118 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_119 = __nm_bofs(((t_118) as i128));
t_120 = v_117.f_0.clone();
t_121 = __nm_bofs(((t_120) as i128));
t_122 = k_std_int_abs_033b994f(t_121);
t_123 = __nm_blt(t_119, t_122);
if (t_123) != 0 {
t_124 = Arc::new(Vec::<Arc<str>>::new());
t_125 = a1.f_0.clone();
t_126 = t_125.f_0.clone();
t_127 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_126));
t_128 = __nm_cat(&*(t_127), &*(Arc::<str>::from(": ")));
t_129 = v_117.f_0.clone();
t_130 = __nm_bofs(((t_129) as i128));
t_131 = __nm_bdec(t_130);
t_132 = __nm_cat(&*(t_128), &*(t_131));
t_133 = __nm_cat(&*(t_132), &*(Arc::<str>::from(" is outside the range of an amount")));
r_134 = { let mut __t = t_124; let __v = t_133; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_134 = Arc::new(Vec::<Arc<str>>::new());
}
r_135 = r_134;
}
_ => {
__nm_trap();
}
}
}
t_136 = k_std_array_concat_2da9cacc_u(r_115, r_135);
t_137 = k_std_array_concat_2da9cacc_u(t_95, t_136);
t_138 = a1.f_4.clone();
{ let __nm_s = t_138;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_140 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_139 = __f0.clone();
r_140 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_141 = a1.f_5.clone();
{ let __nm_s = t_141;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_143 = 0u8;
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_142 = __f0.clone();
r_143 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_144 = k_std_eq_bool_1051e979_u(r_140, r_143);
t_145 = ((t_144) ^ (1u8));
if (t_145) != 0 {
t_146 = Arc::new(Vec::<Arc<str>>::new());
t_147 = a1.f_0.clone();
t_148 = t_147.f_0.clone();
t_149 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_148));
t_150 = __nm_cat(&*(t_149), &*(Arc::<str>::from(": a cap per period needs its period, and a period its cap")));
r_151 = { let mut __t = t_146; let __v = t_150; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_151 = Arc::new(Vec::<Arc<str>>::new());
}
t_152 = k_std_array_concat_2da9cacc_u(t_137, r_151);
t_153 = a1.f_2.clone();
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_155 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_154 = __f0.clone();
r_155 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_156 = a1.f_3.clone();
{ let __nm_s = t_156;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_158 = 1u8;
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_157 = __f0.clone();
r_158 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_159 = a1.f_4.clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_161 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_160 = __f0.clone();
r_161 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_162 = ((r_158) & (r_161));
t_163 = ((r_155) & (t_162));
if (t_163) != 0 {
t_164 = Arc::new(Vec::<Arc<str>>::new());
t_165 = a1.f_0.clone();
t_166 = t_165.f_0.clone();
t_167 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_166));
t_168 = __nm_cat(&*(t_167), &*(Arc::<str>::from(": sets no limit")));
r_169 = { let mut __t = t_164; let __v = t_168; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_169 = Arc::new(Vec::<Arc<str>>::new());
}
t_170 = k_std_array_concat_2da9cacc_u(t_152, r_169);
t_171 = a1.f_7.clone();
{ let __nm_s = t_171;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_173 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_172 = __f0.clone();
r_173 = v_172;
}
_ => {
__nm_trap();
}
}
}
t_174 = a1.f_4.clone();
{ let __nm_s = t_174;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_176 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_175 = __f0.clone();
r_176 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_177 = ((r_173) & (r_176));
if (t_177) != 0 {
t_178 = Arc::new(Vec::<Arc<str>>::new());
t_179 = a1.f_0.clone();
t_180 = t_179.f_0.clone();
t_181 = __nm_cat(&*(Arc::<str>::from("ledger limit of ")), &*(t_180));
t_182 = __nm_cat(&*(t_181), &*(Arc::<str>::from(": counts additions only, which needs a cap per period (WG-5598)")));
r_183 = { let mut __t = t_178; let __v = t_182; __nm_push("strata.kernel.ledger.limit_problems", &mut __t, __v); __t };
} else {
r_183 = Arc::new(Vec::<Arc<str>>::new());
}
r_184 = k_std_array_concat_2da9cacc_u(t_170, r_183);
}
_ => {
__nm_trap();
}
}
}
return r_184;
}

pub fn k_strata_kernel_ledger_limits_of_63a1b83b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstd_Option_93418ad5, mut a2: Tstrata_types_LedgerUnit) -> Tstrata_kernel_ledger_Limits {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_1: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_2: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut t_3: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_4: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_8: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_9: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: u8 = 0u8;
let mut t_16: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_17: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut r_20: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_21: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_22: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut x_23: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_24: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_25: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_26: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_27: i64 = 0i64;
let mut r_28: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_29: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_30: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_31: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_32: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_33: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_34: i64 = 0i64;
let mut r_35: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_36: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_37: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_38: i64 = 0i64;
let mut r_39: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_40: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_41: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_42: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_43: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_44: i64 = 0i64;
let mut r_45: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_46: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_47: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_48: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_49: Tstd_Option_04403683 = Tstd_Option_04403683::__nm_zero();
let mut v_50: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_51: i64 = 0i64;
let mut r_52: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_53: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_54: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_55: i64 = 0i64;
let mut r_56: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut x_57: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_58: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_59: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_60: u64 = 0u64;
let mut t_61: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut v_62: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_63: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut r_64: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut r_65: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut r_66: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut x_67: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_68: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_69: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_70: u64 = 0u64;
let mut t_71: Tstd_Option_3e83249f = Tstd_Option_3e83249f::__nm_zero();
let mut v_72: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_73: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut r_74: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut r_75: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut r_76: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut x_77: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_78: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut r_79: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut x_80: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_81: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut r_82: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut x_83: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_84: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_85: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_86: u8 = 0u8;
let mut r_87: u8 = 0u8;
let mut r_88: u8 = 0u8;
let mut x_89: u8 = 0u8;
let mut r_90: Tstrata_kernel_ledger_Limits = Tstrata_kernel_ledger_Limits::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_1 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
t_2 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
t_3 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
r_90 = Tstrata_kernel_ledger_Limits { f_0: t_1, f_1: t_2, f_2: t_3, f_3: 0u8 };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_4 = __f0.clone();
x_5 = a2.f_0.clone();
t_6 = v_4.f_2.clone();
t_7 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.ledger.limits_of");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_13 = t_9.f_0.clone();
t_14 = t_13.f_0.clone();
t_15 = __nm_seq(&*(t_14), &*(x_5.clone()));
t_16 = t_9.f_1.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_18 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_17 = __f0.clone();
r_18 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_19 = ((t_15) & (r_18));
if (t_19) != 0 {
r_20 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_9)) };
} else {
r_20 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
r_22 = r_20;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_21 = __f0.clone();
r_22 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_22;
t_10 = (t_10).wrapping_add(1u64);
}
x_23 = t_8;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_29 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_24.f_2.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_28 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_0.clone();
r_28 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_27)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = x_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_36 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_2.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_35 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_33 = __f0.clone();
t_34 = v_33.f_0.clone();
r_35 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_34)) };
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
x_37 = r_36;
{ let __nm_s = x_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_39 = x_37;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_38 = __f0.clone();
r_39 = x_30;
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_46 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_41 = __f0.clone();
t_42 = v_41.f_3.clone();
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_45 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_43 = __f0.clone();
t_44 = v_43.f_0.clone();
r_45 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_44)) };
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
x_47 = r_46;
{ let __nm_s = x_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_53 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_48 = __f0.clone();
t_49 = v_48.f_3.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_04403683::C0 => {
r_52 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_04403683::C1(__f0) => {
v_50 = __f0.clone();
t_51 = v_50.f_0.clone();
r_52 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
{ let __nm_s = x_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_56 = x_54;
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_55 = __f0.clone();
r_56 = x_47;
}
_ => {
__nm_trap();
}
}
}
x_57 = r_56;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_66 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_58 = __f0.clone();
t_59 = v_58.f_4.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_65 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_60 = __f0.clone();
t_61 = v_58.f_5.clone();
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_64 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_62 = __f0.clone();
t_63 = Tstd_Tuple2_5da6abea { f_0: v_60, f_1: v_62 };
r_64 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C1(t_63)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
{ let __nm_s = x_23.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_76 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_68 = __f0.clone();
t_69 = v_68.f_4.clone();
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_75 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_70 = __f0.clone();
t_71 = v_68.f_5.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_3e83249f::C0 => {
r_74 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C0) };
}
__nm_Tstd_Option_3e83249f::C1(__f0) => {
v_72 = __f0.clone();
t_73 = Tstd_Tuple2_5da6abea { f_0: v_70, f_1: v_72 };
r_74 = Tstd_Option_f4e579db { v: Arc::new(__nm_Tstd_Option_f4e579db::C1(t_73)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
{ let __nm_s = x_67.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f4e579db::C0 => {
r_79 = x_77;
}
__nm_Tstd_Option_f4e579db::C1(__f0) => {
v_78 = __f0.clone();
r_79 = x_67.clone();
}
_ => {
__nm_trap();
}
}
}
x_80 = r_79;
{ let __nm_s = x_67;
match &*__nm_s.v {
__nm_Tstd_Option_f4e579db::C0 => {
r_82 = x_23;
}
__nm_Tstd_Option_f4e579db::C1(__f0) => {
v_81 = __f0.clone();
r_82 = a1;
}
_ => {
__nm_trap();
}
}
}
x_83 = r_82;
{ let __nm_s = x_83;
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_88 = 0u8;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_84 = __f0.clone();
t_85 = v_84.f_7.clone();
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_87 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_86 = __f0.clone();
r_87 = v_86;
}
_ => {
__nm_trap();
}
}
}
r_88 = r_87;
}
_ => {
__nm_trap();
}
}
}
x_89 = r_88;
r_90 = Tstrata_kernel_ledger_Limits { f_0: x_40, f_1: x_57, f_2: x_80, f_3: x_89 };
}
_ => {
__nm_trap();
}
}
}
return r_90;
}

pub fn k_strata_kernel_ledger_loaded_entries_697cb0d4_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerAccountId) -> Arc<Vec<Tstrata_types_LedgerEntry>> {
let mut t_0: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_1: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_7: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_8: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
t_0 = a0.f_9.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_8 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = v_1.f_1.clone();
t_4 = k_strata_kernel_ledger_account_key_30bdee25(a1);
t_5 = k_std_map_get_1c58c2e9_u(t_2, t_3, t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_7 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_6 = __f0.clone();
r_7 = v_6;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>> { k_strata_kernel_ledger_may_hear_33bcf88c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_0(mut cp_26: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>> { k_strata_kernel_ledger_may_hear_33bcf88c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_1(mut cp_24: Tstrata_types_TenantState, mut cp_25: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>> {
return { let __c0 = cp_24; let __c1 = cp_25; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>> { k_strata_kernel_ledger_may_hear_33bcf88c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_2(mut cp_21: Tstrata_types_TenantState, mut cp_22: Tstrata_types_Principal, mut cp_23: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>> {
return { let __c0 = cp_21; let __c1 = cp_22; let __c2 = a0; let __c3 = cp_23; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> u8> { k_strata_kernel_ledger_may_hear_33bcf88c_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_3(mut cp_17: Tstrata_types_TenantState, mut cp_18: Tstrata_types_Principal, mut cp_19: Tstrata_types_LedgerOwner, mut cp_20: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = cp_19; let __c3 = cp_20; let __c4 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_ledger_may_hear_33bcf88c_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_ledger_may_hear_33bcf88c_l_4(mut cp_5: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_LedgerOwner, mut cp_11: Tstrata_types_Timestamp, mut cp_13: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> u8 {
let mut t_8: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_9: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_10: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_12: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut r_14: u8 = 0u8;
let mut v_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_16: u8 = 0u8;
t_8 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7.clone())) };
t_9 = k_strata_kernel_ledger_may_read_98ad4855_u(cp_5.clone(), cp_6.clone(), t_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_10 = __f0.clone();
{ let __nm_s = v_10;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
r_14 = 1u8;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
t_12 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_7)) };
r_14 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(cp_5, cp_6, cp_11, t_12, cp_13, a0);
}
_ => {
__nm_trap();
}
}
}
r_16 = r_14;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_15 = __f0.clone();
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_16;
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

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { k_strata_kernel_ledger_may_read_account_97bf67c3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>) };
}

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3_l_0(mut cp_9: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> u8 { k_strata_kernel_ledger_may_read_account_97bf67c3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>) };
}

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_types_LedgerOwner) -> u8 {
let mut t_4: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_5: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_6: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut v_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_8: u8 = 0u8;
t_4 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a0)) };
t_5 = k_strata_kernel_ledger_may_read_98ad4855_u(cp_2, cp_3, t_4);
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_6 = __f0.clone();
r_8 = 1u8;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_7 = __f0.clone();
r_8 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_ledger_may_read_account_97bf67c3_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_LedgerOwner) -> u8 {
let mut t_0: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_1: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_2: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut v_3: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a2)) };
t_1 = k_strata_kernel_ledger_may_read_98ad4855_u(a0, a1, t_0);
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_2 = __f0.clone();
r_4 = 1u8;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_3 = __f0.clone();
r_4 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_no_account_9eef99d8(mut a0: u8) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
return k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, Arc::<str>::from("ledger:unknown-account"), Arc::<str>::from("no such ledger account"));
}

pub fn k_strata_kernel_ledger_own_owner_6b1aac48(mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3847f1f4 {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_5: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_11: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_14: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_15: Tstrata_types_Result_3847f1f4 = Tstrata_types_Result_3847f1f4::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_2 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_3 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read-own"), f_1: 0u8, f_2: Arc::<str>::from("no signed-in person") };
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.ledger.own_owner", &mut __t, __v); __t };
t_5 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_6 = Tstrata_types_DomainError { f_0: t_1, f_1: Arc::<str>::from("a read of one's own ledger account needs a signed-in person"), f_2: t_4, f_3: t_5 };
r_15 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C1(t_6)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_8 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_9 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read-own"), f_1: 0u8, f_2: Arc::<str>::from("no signed-in person") };
t_10 = { let mut __t = t_8; let __v = t_9; __nm_push("strata.kernel.ledger.own_owner", &mut __t, __v); __t };
t_11 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_12 = Tstrata_types_DomainError { f_0: t_7, f_1: Arc::<str>::from("a read of one's own ledger account needs a signed-in person"), f_2: t_10, f_3: t_11 };
r_15 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C1(t_12)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_13 = __f0.clone();
t_14 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_13)) };
r_15 = Tstrata_types_Result_3847f1f4 { v: Arc::new(__nm_Tstrata_types_Result_3847f1f4::C0(t_14)) };
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_ledger_page_d6bef7f7_u(mut a0: Tstd_Option_e029f5cd, mut a1: u32, mut a2: u32) -> Tstrata_types_Result_3de91a2c {
let mut v_0: u32 = 0u32;
let mut r_1: u32 = 0u32;
let mut x_2: u32 = 0u32;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_13: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut r_14: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_1 = a1;
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_0 = __f0.clone();
r_1 = v_0;
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = (((x_2) == (0u32)) as u8);
if (t_3) != 0 {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_5 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_4, Arc::<str>::from("ledger:page"), Arc::<str>::from("a page holds at least one item"));
r_14 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_5)) };
} else {
t_6 = (((a2) < (x_2)) as u8);
if (t_6) != 0 {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_8 = __nm_bofu(((a2) as u128));
t_9 = __nm_bdec(t_8);
t_10 = __nm_cat(&*(Arc::<str>::from("a page holds at most ")), &*(t_9));
t_11 = __nm_cat(&*(t_10), &*(Arc::<str>::from(" items")));
t_12 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_7, Arc::<str>::from("ledger:page"), t_11);
r_13 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C1(t_12)) };
} else {
r_13 = Tstrata_types_Result_3de91a2c { v: Arc::new(__nm_Tstrata_types_Result_3de91a2c::C0(x_2)) };
}
r_14 = r_13;
}
return r_14;
}

pub fn k_strata_kernel_ledger_partial_523eab0e(mut a0: Tstrata_types_LedgerState) -> Arc<dyn Fn(Tstrata_types_LedgerNeed) -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerNeed| -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState> { k_strata_kernel_ledger_partial_523eab0e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerNeed) -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState>>) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_0(mut cp_377: Tstrata_types_LedgerState, mut a0: Tstrata_types_LedgerNeed) -> Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState> {
return { let __c0 = a0; let __c1 = cp_377; (Arc::new(move |_a0: Tstrata_types_LedgerState| -> Tstrata_types_LedgerState { k_strata_kernel_ledger_partial_523eab0e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerState) -> Tstrata_types_LedgerState>) };
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_1(mut cp_2: Tstrata_types_LedgerNeed, mut cp_4: Tstrata_types_LedgerState, mut a0: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut v_3: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_9: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_12: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_15: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_16: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_22: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_23: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_24: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_25: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: u8 = 0u8;
let mut r_31: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_32: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_33: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_34: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_35: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_36: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_37: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_41: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_43: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_44: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_45: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_53: u8 = 0u8;
let mut t_54: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_55: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_58: u64 = 0u64;
let mut t_59: u64 = 0u64;
let mut t_66: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_67: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_68: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_77: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_78: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_79: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_80: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_81: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_82: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_83: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_84: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_85: u32 = 0u32;
let mut t_86: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_87: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_90: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_91: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_92: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_98: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut x_99: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_100: Big = Big::default();
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_106: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_107: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut t_111: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_114: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_115: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_116: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_117: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_118: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_119: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_120: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_121: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_126: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_127: u8 = 0u8;
let mut t_128: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_129: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_130: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_131: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_132: u64 = 0u64;
let mut t_133: u64 = 0u64;
let mut t_140: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_141: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_142: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_143: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_144: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_151: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_152: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_153: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_154: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_155: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_156: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_157: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_158: Tstrata_types_LedgerOrder = Tstrata_types_LedgerOrder::__nm_zero();
let mut v_159: u32 = 0u32;
let mut v_160: u32 = 0u32;
let mut t_168: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_169: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_170: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_171: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_172: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_173: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_174: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_175: u64 = 0u64;
let mut t_176: u64 = 0u64;
let mut t_183: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_184: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_185: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_186: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_187: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_193: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_194: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_195: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: Big = Big::default();
let mut t_200: Big = Big::default();
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut t_203: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_204: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_205: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_206: u64 = 0u64;
let mut t_207: u64 = 0u64;
let mut t_209: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_210: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_211: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_212: Arc<str> = Arc::<str>::from("");
let mut t_213: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut v_214: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_215: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_216: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_217: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_218: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_219: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_220: u64 = 0u64;
let mut t_221: u64 = 0u64;
let mut t_223: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_224: u8 = 0u8;
let mut r_225: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_226: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_227: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_228: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_229: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_230: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_231: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_232: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_235: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_236: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_237: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_238: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_239: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_240: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_241: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_242: u64 = 0u64;
let mut t_243: u64 = 0u64;
let mut t_245: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_246: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_247: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_248: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_249: u8 = 0u8;
let mut r_250: u8 = 0u8;
let mut r_251: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_252: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_253: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_254: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_255: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_256: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_257: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_258: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_259: Arc<str> = Arc::<str>::from("");
let mut t_260: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_261: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_262: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_263: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_264: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_265: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_266: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_267: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_268: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_269: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_270: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_271: u64 = 0u64;
let mut t_272: u64 = 0u64;
let mut t_274: Arc<str> = Arc::<str>::from("");
let mut t_275: u8 = 0u8;
let mut r_276: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_277: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_278: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut x_279: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_280: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_281: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_282: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_283: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_284: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_285: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_286: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_289: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_290: u8 = 0u8;
let mut t_291: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_292: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_293: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_294: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_295: u64 = 0u64;
let mut t_296: u64 = 0u64;
let mut t_302: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_303: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_304: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_305: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_306: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_311: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_312: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_313: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_314: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_315: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_316: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_317: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_318: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_319: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_320: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_321: u64 = 0u64;
let mut t_322: u64 = 0u64;
let mut t_324: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_325: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_326: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_327: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_328: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_329: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_332: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_333: u8 = 0u8;
let mut t_334: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_335: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_336: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_337: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_338: u64 = 0u64;
let mut t_339: u64 = 0u64;
let mut t_345: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_346: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_347: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_348: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_349: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_354: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_355: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_356: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_357: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_358: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_359: i64 = 0i64;
let mut v_360: u32 = 0u32;
let mut t_361: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_362: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_363: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_364: Big = Big::default();
let mut x_365: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_366: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_367: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_368: u64 = 0u64;
let mut t_369: u64 = 0u64;
let mut t_371: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_372: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_373: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_374: Arc<str> = Arc::<str>::from("");
let mut t_375: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_376: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
v_3 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = cp_4.f_0.clone();
t_7 = k_strata_kernel_ledger_account_key_30bdee25(v_3);
t_8 = k_std_map_get_e55d82a7_u(t_5, t_6, t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_15 = a0;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a0.f_0.clone();
t_12 = v_9.f_0.clone();
t_13 = k_strata_kernel_ledger_account_key_30bdee25(t_12);
t_14 = k_std_map_insert_c33152ce_u(t_10, t_11, t_13, v_9);
r_15 = Tstrata_types_LedgerState { f_0: t_14, ..a0 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_15;
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = cp_4.f_1.clone();
t_20 = k_strata_kernel_ledger_account_key_30bdee25(v_16);
t_21 = k_std_map_get_1c58c2e9_u(t_18, t_19, t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_34 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_22 = __f0.clone();
t_23 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_24 = t_23;
t_26 = 0u64;
t_27 = (v_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = v_22[__nm_ix(t_26)].clone();
{ let __nm_s = t_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_29 = t_25.f_3.clone();
t_30 = __nm_seq(&*(t_29), &*(v_17.clone()));
if (t_30) != 0 {
r_31 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_25)) };
} else {
r_31 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_33 = r_31;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_32 = __f0.clone();
r_33 = t_24;
}
_ => {
__nm_trap();
}
}
}
t_24 = r_33;
t_26 = (t_26).wrapping_add(1u64);
}
r_34 = t_24;
}
_ => {
__nm_trap();
}
}
}
x_35 = r_34;
{ let __nm_s = x_35;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
r_82 = a0;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_36 = __f0.clone();
t_37 = v_36.f_0.clone();
x_38 = k_strata_kernel_ledger_account_key_30bdee25(t_37);
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = a0.f_1.clone();
t_41 = k_std_map_get_1c58c2e9_u(t_39, t_40, x_38.clone());
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_43 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_42 = __f0.clone();
r_43 = v_42;
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
t_45 = a0.f_0.clone();
t_46 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_47 = a0.f_1.clone();
t_52 = { let __c0 = v_36.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_48(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_53 = k_std_array_any_618d8fc9_u(t_52, x_44.clone());
if (t_53) != 0 {
r_79 = x_44;
} else {
t_54 = { let mut __t = x_44; let __v = v_36; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_55 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_56 = t_55;
t_58 = 0u64;
t_59 = (t_54.len() as u64);
'l_L_60: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_58) >= (t_59)) as u8)) != 0 {
break 'l_L_60;
} else {
}
t_57 = t_54[__nm_ix(t_58)].clone();
t_66 = { let __c0 = t_57.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_61(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_67 = k_std_array_filter_b5f35768_u(t_66, t_56.clone());
t_68 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_69 = { let mut __t = t_68; let __v = t_57.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_70 = k_std_array_concat_da9859ec_u(t_67, t_69);
t_77 = { let __c0 = t_57; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_71(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_78 = k_std_array_filter_b5f35768_u(t_77, t_56);
t_56 = k_std_array_concat_da9859ec_u(t_70, t_78);
t_58 = (t_58).wrapping_add(1u64);
}
r_79 = t_56;
}
t_80 = k_std_map_insert_9dcaf6ae_u(t_46, t_47, x_38, r_79);
t_81 = a0.f_2.clone();
r_82 = Tstrata_types_LedgerState { f_0: t_45, f_1: t_80, f_2: t_81 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_82;
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
v_85 = __f2.clone();
t_86 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_87 = cp_4.f_1.clone();
t_88 = k_strata_kernel_ledger_account_key_30bdee25(v_83);
t_89 = k_std_map_get_1c58c2e9_u(t_86, t_87, t_88);
{ let __nm_s = t_89;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_91 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_90 = __f0.clone();
r_91 = v_90;
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
t_98 = { let __c0 = v_84; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_93(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
x_99 = k_std_array_filter_b5f35768_u(t_98, x_92);
t_100 = Big::S(0i64);
t_101 = __nm_bofu((((x_99.len() as u64)) as u128));
t_102 = __nm_bofu(((v_85) as u128));
t_103 = k_std_int_min_dc475d91_u(t_101, t_102);
t_104 = __nm_bofu((((x_99.len() as u64)) as u128));
if (((__nm_blt(t_100.clone(), Big::S(0i64))) | (((__nm_blt(t_103.clone(), Big::S(0i64))) | (((__nm_blt(t_104.clone(), t_100.clone())) | (__nm_blt(__nm_bsub(t_104.clone(), t_100.clone()), t_103.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_105 = __nm_arr_slice("strata.kernel.ledger.partial", x_99, ((__nm_btos(t_100)) as u64), ((__nm_btos(t_103)) as u64));
t_106 = a0;
t_108 = 0u64;
t_109 = (t_105.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = t_105[__nm_ix(t_108)].clone();
t_111 = t_107.f_0.clone();
x_112 = k_strata_kernel_ledger_account_key_30bdee25(t_111);
t_113 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_114 = t_106.f_1.clone();
t_115 = k_std_map_get_1c58c2e9_u(t_113, t_114, x_112.clone());
{ let __nm_s = t_115;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_117 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_116 = __f0.clone();
r_117 = v_116;
}
_ => {
__nm_trap();
}
}
}
x_118 = r_117;
t_119 = t_106.f_0.clone();
t_120 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_121 = t_106.f_1.clone();
t_126 = { let __c0 = t_107.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_122(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_127 = k_std_array_any_618d8fc9_u(t_126, x_118.clone());
if (t_127) != 0 {
r_153 = x_118;
} else {
t_128 = { let mut __t = x_118; let __v = t_107; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_129 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_130 = t_129;
t_132 = 0u64;
t_133 = (t_128.len() as u64);
'l_L_134: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_132) >= (t_133)) as u8)) != 0 {
break 'l_L_134;
} else {
}
t_131 = t_128[__nm_ix(t_132)].clone();
t_140 = { let __c0 = t_131.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_135(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_141 = k_std_array_filter_b5f35768_u(t_140, t_130.clone());
t_142 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_143 = { let mut __t = t_142; let __v = t_131.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_144 = k_std_array_concat_da9859ec_u(t_141, t_143);
t_151 = { let __c0 = t_131; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_145(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_152 = k_std_array_filter_b5f35768_u(t_151, t_130);
t_130 = k_std_array_concat_da9859ec_u(t_144, t_152);
t_132 = (t_132).wrapping_add(1u64);
}
r_153 = t_130;
}
t_154 = k_std_map_insert_9dcaf6ae_u(t_120, t_121, x_112, r_153);
t_155 = t_106.f_2.clone();
t_106 = Tstrata_types_LedgerState { f_0: t_119, f_1: t_154, f_2: t_155 };
t_108 = (t_108).wrapping_add(1u64);
}
r_376 = t_106;
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
v_156 = __f0.clone();
v_157 = __f1.clone();
v_158 = __f2.clone();
v_159 = __f3.clone();
v_160 = __f4.clone();
t_168 = { let __c0 = v_156; let __c1 = v_157; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_161(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_169 = cp_4.f_0.clone();
t_170 = k_std_map_values_0d00efc3(t_169);
x_171 = k_std_array_filter_aa6cae92_u(t_168, t_170);
t_172 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_173 = t_172;
t_175 = 0u64;
t_176 = (x_171.len() as u64);
'l_L_177: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_175) >= (t_176)) as u8)) != 0 {
break 'l_L_177;
} else {
}
t_174 = x_171[__nm_ix(t_175)].clone();
t_183 = { let __c0 = v_158.clone(); let __c1 = t_174.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_178(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_184 = k_std_array_filter_aa6cae92_u(t_183, t_173.clone());
t_185 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_186 = { let mut __t = t_185; let __v = t_174.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_187 = k_std_array_concat_bc870d85_u(t_184, t_186);
t_193 = { let __c0 = v_158.clone(); let __c1 = t_174; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_188(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_194 = k_std_array_filter_aa6cae92_u(t_193, t_173);
t_173 = k_std_array_concat_bc870d85_u(t_187, t_194);
t_175 = (t_175).wrapping_add(1u64);
}
x_195 = t_173;
t_196 = Big::S(0i64);
t_197 = __nm_bofu((((x_195.len() as u64)) as u128));
t_198 = __nm_bofu(((v_159) as u128));
t_199 = __nm_bofu(((v_160) as u128));
t_200 = __nm_badd(t_198, t_199);
t_201 = k_std_int_min_dc475d91_u(t_197, t_200);
t_202 = __nm_bofu((((x_195.len() as u64)) as u128));
if (((__nm_blt(t_196.clone(), Big::S(0i64))) | (((__nm_blt(t_201.clone(), Big::S(0i64))) | (((__nm_blt(t_202.clone(), t_196.clone())) | (__nm_blt(__nm_bsub(t_202.clone(), t_196.clone()), t_201.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_203 = __nm_arr_slice("strata.kernel.ledger.partial", x_195, ((__nm_btos(t_196)) as u64), ((__nm_btos(t_201)) as u64));
t_204 = a0;
t_206 = 0u64;
t_207 = (t_203.len() as u64);
'l_L_208: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_206) >= (t_207)) as u8)) != 0 {
break 'l_L_208;
} else {
}
t_205 = t_203[__nm_ix(t_206)].clone();
t_209 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_210 = t_204.f_0.clone();
t_211 = t_205.f_0.clone();
t_212 = k_strata_kernel_ledger_account_key_30bdee25(t_211);
t_213 = k_std_map_insert_c33152ce_u(t_209, t_210, t_212, t_205);
t_204 = Tstrata_types_LedgerState { f_0: t_213, ..t_204 };
t_206 = (t_206).wrapping_add(1u64);
}
r_376 = t_204;
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
v_214 = __f0.clone();
t_215 = cp_4.f_0.clone();
t_216 = k_std_map_values_0d00efc3(t_215);
t_217 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_218 = t_217;
t_220 = 0u64;
t_221 = (t_216.len() as u64);
'l_L_222: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_220) >= (t_221)) as u8)) != 0 {
break 'l_L_222;
} else {
}
t_219 = t_216[__nm_ix(t_220)].clone();
{ let __nm_s = t_218.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_223 = t_219.f_2.clone();
t_224 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_223, v_214.clone());
if (t_224) != 0 {
r_225 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_219)) };
} else {
r_225 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
r_227 = r_225;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_226 = __f0.clone();
r_227 = t_218;
}
_ => {
__nm_trap();
}
}
}
t_218 = r_227;
t_220 = (t_220).wrapping_add(1u64);
}
x_228 = t_218;
{ let __nm_s = x_228;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_235 = a0;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_229 = __f0.clone();
t_230 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_231 = a0.f_0.clone();
t_232 = v_229.f_0.clone();
t_233 = k_strata_kernel_ledger_account_key_30bdee25(t_232);
t_234 = k_std_map_insert_c33152ce_u(t_230, t_231, t_233, v_229);
r_235 = Tstrata_types_LedgerState { f_0: t_234, ..a0 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_235;
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
v_236 = __f0.clone();
t_237 = cp_4.f_0.clone();
t_238 = k_std_map_values_0d00efc3(t_237);
t_239 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_240 = t_239;
t_242 = 0u64;
t_243 = (t_238.len() as u64);
'l_L_244: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_242) >= (t_243)) as u8)) != 0 {
break 'l_L_244;
} else {
}
t_241 = t_238[__nm_ix(t_242)].clone();
{ let __nm_s = t_240.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_245 = t_241.f_1.clone();
{ let __nm_s = t_245;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_250 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_246 = __f0.clone();
{ let __nm_s = v_246;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_247 = __f0.clone();
r_249 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_248 = __f0.clone();
r_249 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_248, v_236.clone());
}
_ => {
__nm_trap();
}
}
}
r_250 = r_249;
}
_ => {
__nm_trap();
}
}
}
if (r_250) != 0 {
r_251 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_241)) };
} else {
r_251 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
r_253 = r_251;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_252 = __f0.clone();
r_253 = t_240;
}
_ => {
__nm_trap();
}
}
}
t_240 = r_253;
t_242 = (t_242).wrapping_add(1u64);
}
x_254 = t_240;
{ let __nm_s = x_254;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_261 = a0;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_255 = __f0.clone();
t_256 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_257 = a0.f_0.clone();
t_258 = v_255.f_0.clone();
t_259 = k_strata_kernel_ledger_account_key_30bdee25(t_258);
t_260 = k_std_map_insert_c33152ce_u(t_256, t_257, t_259, v_255);
r_261 = Tstrata_types_LedgerState { f_0: t_260, ..a0 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_261;
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
v_262 = __f0.clone();
v_263 = __f1.clone();
v_264 = __f2.clone();
t_265 = cp_4.f_2.clone();
{ let __nm_s = t_265;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_267 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_266 = __f0.clone();
r_267 = v_266;
}
_ => {
__nm_trap();
}
}
}
t_268 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
t_269 = t_268;
t_271 = 0u64;
t_272 = (r_267.len() as u64);
'l_L_273: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_271) >= (t_272)) as u8)) != 0 {
break 'l_L_273;
} else {
}
t_270 = r_267[__nm_ix(t_271)].clone();
{ let __nm_s = t_269.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_274 = v_264.f_0.clone();
t_275 = k_strata_kernel_ledger_is_account_limit_446384ee_u(t_270.clone(), v_262.clone(), v_263.clone(), t_274);
if (t_275) != 0 {
r_276 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_270)) };
} else {
r_276 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
r_278 = r_276;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_277 = __f0.clone();
r_278 = t_269;
}
_ => {
__nm_trap();
}
}
}
t_269 = r_278;
t_271 = (t_271).wrapping_add(1u64);
}
x_279 = t_269;
{ let __nm_s = x_279;
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_315 = a0;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_280 = __f0.clone();
t_281 = a0.f_2.clone();
{ let __nm_s = t_281;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_283 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_282 = __f0.clone();
r_283 = v_282;
}
_ => {
__nm_trap();
}
}
}
x_284 = r_283;
t_285 = a0.f_0.clone();
t_286 = a0.f_1.clone();
t_289 = { let __c0 = v_280.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_287(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_290 = k_std_array_any_b535d3c4_u(t_289, x_284.clone());
if (t_290) != 0 {
r_313 = x_284;
} else {
t_291 = { let mut __t = x_284; let __v = v_280; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_292 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_293 = t_292;
t_295 = 0u64;
t_296 = (t_291.len() as u64);
'l_L_297: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_295) >= (t_296)) as u8)) != 0 {
break 'l_L_297;
} else {
}
t_294 = t_291[__nm_ix(t_295)].clone();
t_302 = { let __c0 = t_294.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_298(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_303 = k_std_array_filter_8eab7c17_u(t_302, t_293.clone());
t_304 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_305 = { let mut __t = t_304; let __v = t_294.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_306 = k_std_array_concat_006338b0_u(t_303, t_305);
t_311 = { let __c0 = t_294; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_307(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_312 = k_std_array_filter_8eab7c17_u(t_311, t_293);
t_293 = k_std_array_concat_006338b0_u(t_306, t_312);
t_295 = (t_295).wrapping_add(1u64);
}
r_313 = t_293;
}
t_314 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_313)) };
r_315 = Tstrata_types_LedgerState { f_0: t_285, f_1: t_286, f_2: t_314 };
}
_ => {
__nm_trap();
}
}
}
r_376 = r_315;
}
__nm_Tstrata_types_LedgerNeed::C7 => {
t_316 = cp_4.f_2.clone();
{ let __nm_s = t_316;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_318 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_317 = __f0.clone();
r_318 = v_317;
}
_ => {
__nm_trap();
}
}
}
t_319 = a0;
t_321 = 0u64;
t_322 = (r_318.len() as u64);
'l_L_323: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_321) >= (t_322)) as u8)) != 0 {
break 'l_L_323;
} else {
}
t_320 = r_318[__nm_ix(t_321)].clone();
t_324 = t_319.f_2.clone();
{ let __nm_s = t_324;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_326 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_325 = __f0.clone();
r_326 = v_325;
}
_ => {
__nm_trap();
}
}
}
x_327 = r_326;
t_328 = t_319.f_0.clone();
t_329 = t_319.f_1.clone();
t_332 = { let __c0 = t_320.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_330(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_333 = k_std_array_any_b535d3c4_u(t_332, x_327.clone());
if (t_333) != 0 {
r_356 = x_327;
} else {
t_334 = { let mut __t = x_327; let __v = t_320; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_335 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_336 = t_335;
t_338 = 0u64;
t_339 = (t_334.len() as u64);
'l_L_340: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_338) >= (t_339)) as u8)) != 0 {
break 'l_L_340;
} else {
}
t_337 = t_334[__nm_ix(t_338)].clone();
t_345 = { let __c0 = t_337.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_341(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_346 = k_std_array_filter_8eab7c17_u(t_345, t_336.clone());
t_347 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_348 = { let mut __t = t_347; let __v = t_337.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_349 = k_std_array_concat_006338b0_u(t_346, t_348);
t_354 = { let __c0 = t_337; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_l_350(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_355 = k_std_array_filter_8eab7c17_u(t_354, t_336);
t_336 = k_std_array_concat_006338b0_u(t_349, t_355);
t_338 = (t_338).wrapping_add(1u64);
}
r_356 = t_336;
}
t_357 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_356)) };
t_319 = Tstrata_types_LedgerState { f_0: t_328, f_1: t_329, f_2: t_357 };
t_321 = (t_321).wrapping_add(1u64);
}
r_376 = t_319;
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
v_358 = __f0.clone();
v_359 = __f1.clone();
v_360 = __f2.clone();
t_361 = cp_4.f_0.clone();
t_362 = k_std_map_values_0d00efc3(t_361);
t_363 = Tstrata_types_Timestamp { f_0: v_359 };
t_364 = __nm_bofu(((v_360) as u128));
x_365 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(t_362, v_358, t_363, t_364);
t_366 = a0;
t_368 = 0u64;
t_369 = (x_365.len() as u64);
'l_L_370: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_368) >= (t_369)) as u8)) != 0 {
break 'l_L_370;
} else {
}
t_367 = x_365[__nm_ix(t_368)].clone();
t_371 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_372 = t_366.f_0.clone();
t_373 = t_367.f_0.clone();
t_374 = k_strata_kernel_ledger_account_key_30bdee25(t_373);
t_375 = k_std_map_insert_c33152ce_u(t_371, t_372, t_374, t_367);
t_366 = Tstrata_types_LedgerState { f_0: t_375, ..t_366 };
t_368 = (t_368).wrapping_add(1u64);
}
r_376 = t_366;
}
_ => {
__nm_trap();
}
}
}
return r_376;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_122(mut cp_123: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_124: u64 = 0u64;
let mut t_125: u64 = 0u64;
t_124 = a0.f_1.clone();
t_125 = cp_123.f_1.clone();
return (((t_124) == (t_125)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_135(mut cp_136: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_137: u64 = 0u64;
let mut t_138: u64 = 0u64;
let mut t_139: u8 = 0u8;
t_137 = cp_136.f_1.clone();
t_138 = a0.f_1.clone();
t_139 = (((t_137) < (t_138)) as u8);
return ((t_139) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_145(mut cp_146: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_147: u64 = 0u64;
let mut t_148: u64 = 0u64;
let mut t_149: u8 = 0u8;
let mut t_150: u8 = 0u8;
t_147 = cp_146.f_1.clone();
t_148 = a0.f_1.clone();
t_149 = (((t_147) < (t_148)) as u8);
t_150 = ((t_149) ^ (1u8));
return ((t_150) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_161(mut cp_163: Tstrata_types_LedgerUnit, mut cp_166: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_162: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_164: u8 = 0u8;
let mut t_165: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_167: u8 = 0u8;
t_162 = a0.f_2.clone();
t_164 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_162, cp_163);
t_165 = a0.f_3.clone();
t_167 = k_strata_types_LedgerScope_eq_0e7e183a_u(t_165, cp_166);
return ((t_164) & (t_167));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_178(mut cp_179: Tstrata_types_LedgerOrder, mut cp_180: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_181: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_182: u8 = 0u8;
t_181 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_179, a0, cp_180);
{ let __nm_s = t_181;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_182 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_182 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_182 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_182;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_188(mut cp_189: Tstrata_types_LedgerOrder, mut cp_190: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_191: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_192: u8 = 0u8;
t_191 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_189, a0, cp_190);
{ let __nm_s = t_191;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_192 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_192 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_192 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_192) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_287(mut cp_288: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_288);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_298(mut cp_299: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_300: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_301: u8 = 0u8;
t_300 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_299);
{ let __nm_s = t_300;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_301 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_301 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_301 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_301;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_307(mut cp_308: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_309: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_310: u8 = 0u8;
t_309 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_308);
{ let __nm_s = t_309;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_310 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_310 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_310 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_310) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_330(mut cp_331: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_331);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_341(mut cp_342: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_343: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_344: u8 = 0u8;
t_343 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_342);
{ let __nm_s = t_343;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_344 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_344 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_344 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_344;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_350(mut cp_351: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_352: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_353: u8 = 0u8;
t_352 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_351);
{ let __nm_s = t_352;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_353 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_353 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_353 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_353) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_48(mut cp_49: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
t_50 = a0.f_1.clone();
t_51 = cp_49.f_1.clone();
return (((t_50) == (t_51)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_61(mut cp_62: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_63: u64 = 0u64;
let mut t_64: u64 = 0u64;
let mut t_65: u8 = 0u8;
t_63 = cp_62.f_1.clone();
t_64 = a0.f_1.clone();
t_65 = (((t_63) < (t_64)) as u8);
return ((t_65) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_71(mut cp_72: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
t_73 = cp_72.f_1.clone();
t_74 = a0.f_1.clone();
t_75 = (((t_73) < (t_74)) as u8);
t_76 = ((t_75) ^ (1u8));
return ((t_76) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_l_93(mut cp_94: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_95: u64 = 0u64;
let mut t_96: u64 = 0u64;
let mut r_97: u8 = 0u8;
{ let __nm_s = cp_94;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_97 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_95 = __f0.clone();
t_96 = a0.f_1.clone();
r_97 = (((v_95) < (t_96)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u(mut a0: Tstrata_types_LedgerState, mut a1: Tstrata_types_LedgerNeed, mut a2: Tstrata_types_LedgerState) -> Tstrata_types_LedgerState {
let mut v_0: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_5: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_8: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_11: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_12: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_18: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_19: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_20: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_21: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: u8 = 0u8;
let mut r_27: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_28: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_29: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_30: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut x_31: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_32: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_33: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_37: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_38: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_39: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_41: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_43: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_49: u8 = 0u8;
let mut t_50: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_52: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_53: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_62: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_63: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_66: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_73: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_74: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_75: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_76: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_77: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_78: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_79: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_80: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_81: u32 = 0u32;
let mut t_82: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_83: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_86: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_87: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_88: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_94: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut x_95: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_102: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_103: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_104: u64 = 0u64;
let mut t_105: u64 = 0u64;
let mut t_107: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_110: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_111: Tstd_Option_b0fec59b = Tstd_Option_b0fec59b::__nm_zero();
let mut v_112: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_113: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_114: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_115: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_116: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_117: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_122: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_123: u8 = 0u8;
let mut t_124: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_127: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_128: u64 = 0u64;
let mut t_129: u64 = 0u64;
let mut t_136: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_137: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_138: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_139: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_147: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_148: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_149: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_150: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_151: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_152: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_153: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_154: Tstrata_types_LedgerOrder = Tstrata_types_LedgerOrder::__nm_zero();
let mut v_155: u32 = 0u32;
let mut v_156: u32 = 0u32;
let mut t_164: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_165: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_166: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_167: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_168: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_170: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_171: u64 = 0u64;
let mut t_172: u64 = 0u64;
let mut t_179: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_180: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_181: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_182: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_183: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_189: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_190: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_191: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_192: Big = Big::default();
let mut t_193: Big = Big::default();
let mut t_194: Big = Big::default();
let mut t_195: Big = Big::default();
let mut t_196: Big = Big::default();
let mut t_197: Big = Big::default();
let mut t_198: Big = Big::default();
let mut t_199: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_200: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_201: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_202: u64 = 0u64;
let mut t_203: u64 = 0u64;
let mut t_205: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_206: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_207: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut v_210: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_211: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_212: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_213: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_214: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_215: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_216: u64 = 0u64;
let mut t_217: u64 = 0u64;
let mut t_219: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_220: u8 = 0u8;
let mut r_221: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_222: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_223: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_224: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_225: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_226: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_227: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_228: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_231: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_232: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_233: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_234: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_235: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_236: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_237: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_238: u64 = 0u64;
let mut t_239: u64 = 0u64;
let mut t_241: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_242: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_243: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_244: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_245: u8 = 0u8;
let mut r_246: u8 = 0u8;
let mut r_247: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_248: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_249: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_250: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_251: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_252: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_253: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_254: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_257: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut v_258: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_259: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_260: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_261: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_262: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_263: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_264: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_265: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_266: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_267: u64 = 0u64;
let mut t_268: u64 = 0u64;
let mut t_270: Arc<str> = Arc::<str>::from("");
let mut t_271: u8 = 0u8;
let mut r_272: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_273: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut r_274: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut x_275: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut v_276: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_277: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_278: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_279: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_280: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_281: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_282: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_285: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_286: u8 = 0u8;
let mut t_287: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_288: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_290: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_291: u64 = 0u64;
let mut t_292: u64 = 0u64;
let mut t_298: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_299: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_300: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_301: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_302: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_307: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_308: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_309: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_310: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_311: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_312: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_313: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_314: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_315: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_316: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_317: u64 = 0u64;
let mut t_318: u64 = 0u64;
let mut t_320: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_321: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_322: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_323: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_324: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_325: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_328: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_329: u8 = 0u8;
let mut t_330: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_331: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_332: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_333: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_334: u64 = 0u64;
let mut t_335: u64 = 0u64;
let mut t_341: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_342: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_343: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_344: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_345: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_350: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>);
let mut t_351: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_352: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_353: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_354: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_355: i64 = 0i64;
let mut v_356: u32 = 0u32;
let mut t_357: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_358: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_359: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_360: Big = Big::default();
let mut x_361: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_362: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_363: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_364: u64 = 0u64;
let mut t_365: u64 = 0u64;
let mut t_367: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_368: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_369: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_370: Arc<str> = Arc::<str>::from("");
let mut t_371: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut r_372: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerNeed::C0(__f0) => {
v_0 = __f0.clone();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_ledger_account_key_30bdee25(v_0);
t_4 = k_std_map_get_e55d82a7_u(t_1, t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_11 = a2;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = a2.f_0.clone();
t_8 = v_5.f_0.clone();
t_9 = k_strata_kernel_ledger_account_key_30bdee25(t_8);
t_10 = k_std_map_insert_c33152ce_u(t_6, t_7, t_9, v_5);
r_11 = Tstrata_types_LedgerState { f_0: t_10, ..a2 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_11;
}
__nm_Tstrata_types_LedgerNeed::C1(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = a0.f_1.clone();
t_16 = k_strata_kernel_ledger_account_key_30bdee25(v_12);
t_17 = k_std_map_get_1c58c2e9_u(t_14, t_15, t_16);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_30 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_18 = __f0.clone();
t_19 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_20 = t_19;
t_22 = 0u64;
t_23 = (v_18.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = v_18[__nm_ix(t_22)].clone();
{ let __nm_s = t_20.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_25 = t_21.f_3.clone();
t_26 = __nm_seq(&*(t_25), &*(v_13.clone()));
if (t_26) != 0 {
r_27 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_21)) };
} else {
r_27 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_29 = r_27;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_28 = __f0.clone();
r_29 = t_20;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_29;
t_22 = (t_22).wrapping_add(1u64);
}
r_30 = t_20;
}
_ => {
__nm_trap();
}
}
}
x_31 = r_30;
{ let __nm_s = x_31;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
r_78 = a2;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_32 = __f0.clone();
t_33 = v_32.f_0.clone();
x_34 = k_strata_kernel_ledger_account_key_30bdee25(t_33);
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = a2.f_1.clone();
t_37 = k_std_map_get_1c58c2e9_u(t_35, t_36, x_34.clone());
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_39 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_38 = __f0.clone();
r_39 = v_38;
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = a2.f_0.clone();
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_43 = a2.f_1.clone();
t_48 = { let __c0 = v_32.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_44(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_49 = k_std_array_any_618d8fc9_u(t_48, x_40.clone());
if (t_49) != 0 {
r_75 = x_40;
} else {
t_50 = { let mut __t = x_40; let __v = v_32; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_51 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_52 = t_51;
t_54 = 0u64;
t_55 = (t_50.len() as u64);
'l_L_56: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_54) >= (t_55)) as u8)) != 0 {
break 'l_L_56;
} else {
}
t_53 = t_50[__nm_ix(t_54)].clone();
t_62 = { let __c0 = t_53.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_57(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_63 = k_std_array_filter_b5f35768_u(t_62, t_52.clone());
t_64 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_65 = { let mut __t = t_64; let __v = t_53.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_66 = k_std_array_concat_da9859ec_u(t_63, t_65);
t_73 = { let __c0 = t_53; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_67(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_74 = k_std_array_filter_b5f35768_u(t_73, t_52);
t_52 = k_std_array_concat_da9859ec_u(t_66, t_74);
t_54 = (t_54).wrapping_add(1u64);
}
r_75 = t_52;
}
t_76 = k_std_map_insert_9dcaf6ae_u(t_42, t_43, x_34, r_75);
t_77 = a2.f_2.clone();
r_78 = Tstrata_types_LedgerState { f_0: t_41, f_1: t_76, f_2: t_77 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_78;
}
__nm_Tstrata_types_LedgerNeed::C2(__f0, __f1, __f2) => {
v_79 = __f0.clone();
v_80 = __f1.clone();
v_81 = __f2.clone();
t_82 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_83 = a0.f_1.clone();
t_84 = k_strata_kernel_ledger_account_key_30bdee25(v_79);
t_85 = k_std_map_get_1c58c2e9_u(t_82, t_83, t_84);
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_87 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_86 = __f0.clone();
r_87 = v_86;
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
t_94 = { let __c0 = v_80; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_89(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
x_95 = k_std_array_filter_b5f35768_u(t_94, x_88);
t_96 = Big::S(0i64);
t_97 = __nm_bofu((((x_95.len() as u64)) as u128));
t_98 = __nm_bofu(((v_81) as u128));
t_99 = k_std_int_min_dc475d91_u(t_97, t_98);
t_100 = __nm_bofu((((x_95.len() as u64)) as u128));
if (((__nm_blt(t_96.clone(), Big::S(0i64))) | (((__nm_blt(t_99.clone(), Big::S(0i64))) | (((__nm_blt(t_100.clone(), t_96.clone())) | (__nm_blt(__nm_bsub(t_100.clone(), t_96.clone()), t_99.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_101 = __nm_arr_slice("strata.kernel.ledger.partial", x_95, ((__nm_btos(t_96)) as u64), ((__nm_btos(t_99)) as u64));
t_102 = a2;
t_104 = 0u64;
t_105 = (t_101.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = t_101[__nm_ix(t_104)].clone();
t_107 = t_103.f_0.clone();
x_108 = k_strata_kernel_ledger_account_key_30bdee25(t_107);
t_109 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_110 = t_102.f_1.clone();
t_111 = k_std_map_get_1c58c2e9_u(t_109, t_110, x_108.clone());
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_b0fec59b::C0 => {
r_113 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
}
__nm_Tstd_Option_b0fec59b::C1(__f0) => {
v_112 = __f0.clone();
r_113 = v_112;
}
_ => {
__nm_trap();
}
}
}
x_114 = r_113;
t_115 = t_102.f_0.clone();
t_116 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_117 = t_102.f_1.clone();
t_122 = { let __c0 = t_103.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_118(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_123 = k_std_array_any_618d8fc9_u(t_122, x_114.clone());
if (t_123) != 0 {
r_149 = x_114;
} else {
t_124 = { let mut __t = x_114; let __v = t_103; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_125 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_126 = t_125;
t_128 = 0u64;
t_129 = (t_124.len() as u64);
'l_L_130: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_128) >= (t_129)) as u8)) != 0 {
break 'l_L_130;
} else {
}
t_127 = t_124[__nm_ix(t_128)].clone();
t_136 = { let __c0 = t_127.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_131(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_137 = k_std_array_filter_b5f35768_u(t_136, t_126.clone());
t_138 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_139 = { let mut __t = t_138; let __v = t_127.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_140 = k_std_array_concat_da9859ec_u(t_137, t_139);
t_147 = { let __c0 = t_127; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_141(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_148 = k_std_array_filter_b5f35768_u(t_147, t_126);
t_126 = k_std_array_concat_da9859ec_u(t_140, t_148);
t_128 = (t_128).wrapping_add(1u64);
}
r_149 = t_126;
}
t_150 = k_std_map_insert_9dcaf6ae_u(t_116, t_117, x_108, r_149);
t_151 = t_102.f_2.clone();
t_102 = Tstrata_types_LedgerState { f_0: t_115, f_1: t_150, f_2: t_151 };
t_104 = (t_104).wrapping_add(1u64);
}
r_372 = t_102;
}
__nm_Tstrata_types_LedgerNeed::C3(__f0, __f1, __f2, __f3, __f4) => {
v_152 = __f0.clone();
v_153 = __f1.clone();
v_154 = __f2.clone();
v_155 = __f3.clone();
v_156 = __f4.clone();
t_164 = { let __c0 = v_152; let __c1 = v_153; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_157(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_165 = a0.f_0.clone();
t_166 = k_std_map_values_0d00efc3(t_165);
x_167 = k_std_array_filter_aa6cae92_u(t_164, t_166);
t_168 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_169 = t_168;
t_171 = 0u64;
t_172 = (x_167.len() as u64);
'l_L_173: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_171) >= (t_172)) as u8)) != 0 {
break 'l_L_173;
} else {
}
t_170 = x_167[__nm_ix(t_171)].clone();
t_179 = { let __c0 = v_154.clone(); let __c1 = t_170.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_174(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_180 = k_std_array_filter_aa6cae92_u(t_179, t_169.clone());
t_181 = Arc::new(Vec::<Tstrata_types_LedgerAccount>::new());
t_182 = { let mut __t = t_181; let __v = t_170.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_183 = k_std_array_concat_bc870d85_u(t_180, t_182);
t_189 = { let __c0 = v_154.clone(); let __c1 = t_170; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_184(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_190 = k_std_array_filter_aa6cae92_u(t_189, t_169);
t_169 = k_std_array_concat_bc870d85_u(t_183, t_190);
t_171 = (t_171).wrapping_add(1u64);
}
x_191 = t_169;
t_192 = Big::S(0i64);
t_193 = __nm_bofu((((x_191.len() as u64)) as u128));
t_194 = __nm_bofu(((v_155) as u128));
t_195 = __nm_bofu(((v_156) as u128));
t_196 = __nm_badd(t_194, t_195);
t_197 = k_std_int_min_dc475d91_u(t_193, t_196);
t_198 = __nm_bofu((((x_191.len() as u64)) as u128));
if (((__nm_blt(t_192.clone(), Big::S(0i64))) | (((__nm_blt(t_197.clone(), Big::S(0i64))) | (((__nm_blt(t_198.clone(), t_192.clone())) | (__nm_blt(__nm_bsub(t_198.clone(), t_192.clone()), t_197.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.partial", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_199 = __nm_arr_slice("strata.kernel.ledger.partial", x_191, ((__nm_btos(t_192)) as u64), ((__nm_btos(t_197)) as u64));
t_200 = a2;
t_202 = 0u64;
t_203 = (t_199.len() as u64);
'l_L_204: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_202) >= (t_203)) as u8)) != 0 {
break 'l_L_204;
} else {
}
t_201 = t_199[__nm_ix(t_202)].clone();
t_205 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_206 = t_200.f_0.clone();
t_207 = t_201.f_0.clone();
t_208 = k_strata_kernel_ledger_account_key_30bdee25(t_207);
t_209 = k_std_map_insert_c33152ce_u(t_205, t_206, t_208, t_201);
t_200 = Tstrata_types_LedgerState { f_0: t_209, ..t_200 };
t_202 = (t_202).wrapping_add(1u64);
}
r_372 = t_200;
}
__nm_Tstrata_types_LedgerNeed::C4(__f0) => {
v_210 = __f0.clone();
t_211 = a0.f_0.clone();
t_212 = k_std_map_values_0d00efc3(t_211);
t_213 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_214 = t_213;
t_216 = 0u64;
t_217 = (t_212.len() as u64);
'l_L_218: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_216) >= (t_217)) as u8)) != 0 {
break 'l_L_218;
} else {
}
t_215 = t_212[__nm_ix(t_216)].clone();
{ let __nm_s = t_214.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_219 = t_215.f_2.clone();
t_220 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_219, v_210.clone());
if (t_220) != 0 {
r_221 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_215)) };
} else {
r_221 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
r_223 = r_221;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_222 = __f0.clone();
r_223 = t_214;
}
_ => {
__nm_trap();
}
}
}
t_214 = r_223;
t_216 = (t_216).wrapping_add(1u64);
}
x_224 = t_214;
{ let __nm_s = x_224;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_231 = a2;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_225 = __f0.clone();
t_226 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_227 = a2.f_0.clone();
t_228 = v_225.f_0.clone();
t_229 = k_strata_kernel_ledger_account_key_30bdee25(t_228);
t_230 = k_std_map_insert_c33152ce_u(t_226, t_227, t_229, v_225);
r_231 = Tstrata_types_LedgerState { f_0: t_230, ..a2 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_231;
}
__nm_Tstrata_types_LedgerNeed::C5(__f0) => {
v_232 = __f0.clone();
t_233 = a0.f_0.clone();
t_234 = k_std_map_values_0d00efc3(t_233);
t_235 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_236 = t_235;
t_238 = 0u64;
t_239 = (t_234.len() as u64);
'l_L_240: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_238) >= (t_239)) as u8)) != 0 {
break 'l_L_240;
} else {
}
t_237 = t_234[__nm_ix(t_238)].clone();
{ let __nm_s = t_236.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_241 = t_237.f_1.clone();
{ let __nm_s = t_241;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_246 = 0u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_242 = __f0.clone();
{ let __nm_s = v_242;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_243 = __f0.clone();
r_245 = 0u8;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_244 = __f0.clone();
r_245 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_244, v_232.clone());
}
_ => {
__nm_trap();
}
}
}
r_246 = r_245;
}
_ => {
__nm_trap();
}
}
}
if (r_246) != 0 {
r_247 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(t_237)) };
} else {
r_247 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
}
r_249 = r_247;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_248 = __f0.clone();
r_249 = t_236;
}
_ => {
__nm_trap();
}
}
}
t_236 = r_249;
t_238 = (t_238).wrapping_add(1u64);
}
x_250 = t_236;
{ let __nm_s = x_250;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_257 = a2;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_251 = __f0.clone();
t_252 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_253 = a2.f_0.clone();
t_254 = v_251.f_0.clone();
t_255 = k_strata_kernel_ledger_account_key_30bdee25(t_254);
t_256 = k_std_map_insert_c33152ce_u(t_252, t_253, t_255, v_251);
r_257 = Tstrata_types_LedgerState { f_0: t_256, ..a2 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_257;
}
__nm_Tstrata_types_LedgerNeed::C6(__f0, __f1, __f2) => {
v_258 = __f0.clone();
v_259 = __f1.clone();
v_260 = __f2.clone();
t_261 = a0.f_2.clone();
{ let __nm_s = t_261;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_263 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_262 = __f0.clone();
r_263 = v_262;
}
_ => {
__nm_trap();
}
}
}
t_264 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
t_265 = t_264;
t_267 = 0u64;
t_268 = (r_263.len() as u64);
'l_L_269: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_267) >= (t_268)) as u8)) != 0 {
break 'l_L_269;
} else {
}
t_266 = r_263[__nm_ix(t_267)].clone();
{ let __nm_s = t_265.clone();
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
t_270 = v_260.f_0.clone();
t_271 = k_strata_kernel_ledger_is_account_limit_446384ee_u(t_266.clone(), v_258.clone(), v_259.clone(), t_270);
if (t_271) != 0 {
r_272 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C1(t_266)) };
} else {
r_272 = Tstd_Option_93418ad5 { v: Arc::new(__nm_Tstd_Option_93418ad5::C0) };
}
r_274 = r_272;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_273 = __f0.clone();
r_274 = t_265;
}
_ => {
__nm_trap();
}
}
}
t_265 = r_274;
t_267 = (t_267).wrapping_add(1u64);
}
x_275 = t_265;
{ let __nm_s = x_275;
match &*__nm_s.v {
__nm_Tstd_Option_93418ad5::C0 => {
r_311 = a2;
}
__nm_Tstd_Option_93418ad5::C1(__f0) => {
v_276 = __f0.clone();
t_277 = a2.f_2.clone();
{ let __nm_s = t_277;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_279 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_278 = __f0.clone();
r_279 = v_278;
}
_ => {
__nm_trap();
}
}
}
x_280 = r_279;
t_281 = a2.f_0.clone();
t_282 = a2.f_1.clone();
t_285 = { let __c0 = v_276.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_283(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_286 = k_std_array_any_b535d3c4_u(t_285, x_280.clone());
if (t_286) != 0 {
r_309 = x_280;
} else {
t_287 = { let mut __t = x_280; let __v = v_276; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_288 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_289 = t_288;
t_291 = 0u64;
t_292 = (t_287.len() as u64);
'l_L_293: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_291) >= (t_292)) as u8)) != 0 {
break 'l_L_293;
} else {
}
t_290 = t_287[__nm_ix(t_291)].clone();
t_298 = { let __c0 = t_290.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_294(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_299 = k_std_array_filter_8eab7c17_u(t_298, t_289.clone());
t_300 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_301 = { let mut __t = t_300; let __v = t_290.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_302 = k_std_array_concat_006338b0_u(t_299, t_301);
t_307 = { let __c0 = t_290; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_303(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_308 = k_std_array_filter_8eab7c17_u(t_307, t_289);
t_289 = k_std_array_concat_006338b0_u(t_302, t_308);
t_291 = (t_291).wrapping_add(1u64);
}
r_309 = t_289;
}
t_310 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_309)) };
r_311 = Tstrata_types_LedgerState { f_0: t_281, f_1: t_282, f_2: t_310 };
}
_ => {
__nm_trap();
}
}
}
r_372 = r_311;
}
__nm_Tstrata_types_LedgerNeed::C7 => {
t_312 = a0.f_2.clone();
{ let __nm_s = t_312;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_314 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_313 = __f0.clone();
r_314 = v_313;
}
_ => {
__nm_trap();
}
}
}
t_315 = a2;
t_317 = 0u64;
t_318 = (r_314.len() as u64);
'l_L_319: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_317) >= (t_318)) as u8)) != 0 {
break 'l_L_319;
} else {
}
t_316 = r_314[__nm_ix(t_317)].clone();
t_320 = t_315.f_2.clone();
{ let __nm_s = t_320;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_322 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_321 = __f0.clone();
r_322 = v_321;
}
_ => {
__nm_trap();
}
}
}
x_323 = r_322;
t_324 = t_315.f_0.clone();
t_325 = t_315.f_1.clone();
t_328 = { let __c0 = t_316.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_326(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_329 = k_std_array_any_b535d3c4_u(t_328, x_323.clone());
if (t_329) != 0 {
r_352 = x_323;
} else {
t_330 = { let mut __t = x_323; let __v = t_316; __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_331 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_332 = t_331;
t_334 = 0u64;
t_335 = (t_330.len() as u64);
'l_L_336: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_334) >= (t_335)) as u8)) != 0 {
break 'l_L_336;
} else {
}
t_333 = t_330[__nm_ix(t_334)].clone();
t_341 = { let __c0 = t_333.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_337(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_342 = k_std_array_filter_8eab7c17_u(t_341, t_332.clone());
t_343 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
t_344 = { let mut __t = t_343; let __v = t_333.clone(); __nm_push("strata.kernel.ledger.partial", &mut __t, __v); __t };
t_345 = k_std_array_concat_006338b0_u(t_342, t_344);
t_350 = { let __c0 = t_333; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_ledger_partial_523eab0e_u_l_346(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
t_351 = k_std_array_filter_8eab7c17_u(t_350, t_332);
t_332 = k_std_array_concat_006338b0_u(t_345, t_351);
t_334 = (t_334).wrapping_add(1u64);
}
r_352 = t_332;
}
t_353 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(r_352)) };
t_315 = Tstrata_types_LedgerState { f_0: t_324, f_1: t_325, f_2: t_353 };
t_317 = (t_317).wrapping_add(1u64);
}
r_372 = t_315;
}
__nm_Tstrata_types_LedgerNeed::C8(__f0, __f1, __f2) => {
v_354 = __f0.clone();
v_355 = __f1.clone();
v_356 = __f2.clone();
t_357 = a0.f_0.clone();
t_358 = k_std_map_values_0d00efc3(t_357);
t_359 = Tstrata_types_Timestamp { f_0: v_355 };
t_360 = __nm_bofu(((v_356) as u128));
x_361 = k_strata_kernel_ledger_expiry_due_accounts_18104ea3_u(t_358, v_354, t_359, t_360);
t_362 = a2;
t_364 = 0u64;
t_365 = (x_361.len() as u64);
'l_L_366: loop {
__nm_tick("strata.kernel.ledger.partial");
if ((((t_364) >= (t_365)) as u8)) != 0 {
break 'l_L_366;
} else {
}
t_363 = x_361[__nm_ix(t_364)].clone();
t_367 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_368 = t_362.f_0.clone();
t_369 = t_363.f_0.clone();
t_370 = k_strata_kernel_ledger_account_key_30bdee25(t_369);
t_371 = k_std_map_insert_c33152ce_u(t_367, t_368, t_370, t_363);
t_362 = Tstrata_types_LedgerState { f_0: t_371, ..t_362 };
t_364 = (t_364).wrapping_add(1u64);
}
r_372 = t_362;
}
_ => {
__nm_trap();
}
}
}
return r_372;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_118(mut cp_119: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_120: u64 = 0u64;
let mut t_121: u64 = 0u64;
t_120 = a0.f_1.clone();
t_121 = cp_119.f_1.clone();
return (((t_120) == (t_121)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_131(mut cp_132: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_133: u64 = 0u64;
let mut t_134: u64 = 0u64;
let mut t_135: u8 = 0u8;
t_133 = cp_132.f_1.clone();
t_134 = a0.f_1.clone();
t_135 = (((t_133) < (t_134)) as u8);
return ((t_135) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_141(mut cp_142: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_143: u64 = 0u64;
let mut t_144: u64 = 0u64;
let mut t_145: u8 = 0u8;
let mut t_146: u8 = 0u8;
t_143 = cp_142.f_1.clone();
t_144 = a0.f_1.clone();
t_145 = (((t_143) < (t_144)) as u8);
t_146 = ((t_145) ^ (1u8));
return ((t_146) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_157(mut cp_159: Tstrata_types_LedgerUnit, mut cp_162: Tstrata_types_LedgerScope, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_158: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_160: u8 = 0u8;
let mut t_161: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_163: u8 = 0u8;
t_158 = a0.f_2.clone();
t_160 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_158, cp_159);
t_161 = a0.f_3.clone();
t_163 = k_strata_types_LedgerScope_eq_0e7e183a_u(t_161, cp_162);
return ((t_160) & (t_163));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_174(mut cp_175: Tstrata_types_LedgerOrder, mut cp_176: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_177: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_178: u8 = 0u8;
t_177 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_175, a0, cp_176);
{ let __nm_s = t_177;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_178 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_178 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_178 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_178;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_184(mut cp_185: Tstrata_types_LedgerOrder, mut cp_186: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_187: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_188: u8 = 0u8;
t_187 = k_strata_kernel_ledger_rank_order_8a7075c3_u(cp_185, a0, cp_186);
{ let __nm_s = t_187;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_188 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_188 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_188 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_188) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_283(mut cp_284: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_284);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_294(mut cp_295: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_296: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_297: u8 = 0u8;
t_296 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_295);
{ let __nm_s = t_296;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_297 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_297 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_297 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_297;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_303(mut cp_304: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_305: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_306: u8 = 0u8;
t_305 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_304);
{ let __nm_s = t_305;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_306 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_306 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_306 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_306) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_326(mut cp_327: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
return k_strata_types_LedgerLimit_eq_7bf1c7a5_u(a0, cp_327);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_337(mut cp_338: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_339: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_340: u8 = 0u8;
t_339 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_338);
{ let __nm_s = t_339;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_340 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_340 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_340 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_340;
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_346(mut cp_347: Tstrata_types_LedgerLimit, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_348: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_349: u8 = 0u8;
t_348 = k_strata_types_LedgerLimit_cmp_9a85570c_u(a0, cp_347);
{ let __nm_s = t_348;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_349 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_349 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_349 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return ((r_349) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_44(mut cp_45: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
t_46 = a0.f_1.clone();
t_47 = cp_45.f_1.clone();
return (((t_46) == (t_47)) as u8);
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_57(mut cp_58: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_61: u8 = 0u8;
t_59 = cp_58.f_1.clone();
t_60 = a0.f_1.clone();
t_61 = (((t_59) < (t_60)) as u8);
return ((t_61) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_67(mut cp_68: Tstrata_types_LedgerEntry, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
t_69 = cp_68.f_1.clone();
t_70 = a0.f_1.clone();
t_71 = (((t_69) < (t_70)) as u8);
t_72 = ((t_71) ^ (1u8));
return ((t_72) ^ (1u8));
}

pub fn k_strata_kernel_ledger_partial_523eab0e_u_l_89(mut cp_90: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_91: u64 = 0u64;
let mut t_92: u64 = 0u64;
let mut r_93: u8 = 0u8;
{ let __nm_s = cp_90;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_93 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_91 = __f0.clone();
t_92 = a0.f_1.clone();
r_93 = (((v_91) < (t_92)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_93;
}

pub fn k_strata_kernel_ledger_period_start_7e1c52fb_u(mut a0: Tstrata_types_LedgerPeriod, mut a1: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: i64 = 0i64;
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: Big = Big::default();
let mut t_10: i64 = 0i64;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut x_13: i64 = 0i64;
let mut t_14: i64 = 0i64;
let mut t_15: i64 = 0i64;
let mut t_16: i64 = 0i64;
let mut t_17: Big = Big::default();
let mut t_18: i64 = 0i64;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut x_21: i64 = 0i64;
let mut t_22: i64 = 0i64;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut x_26: i64 = 0i64;
let mut t_27: i64 = 0i64;
let mut t_28: i64 = 0i64;
let mut t_29: i64 = 0i64;
let mut t_30: i64 = 0i64;
let mut t_31: Big = Big::default();
let mut t_32: i64 = 0i64;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut x_35: i64 = 0i64;
let mut x_36: Tstd_Tuple2_ebe226a8 = Tstd_Tuple2_ebe226a8::__nm_zero();
let mut t_37: i64 = 0i64;
let mut t_38: i64 = 0i64;
let mut t_39: i64 = 0i64;
let mut t_40: i64 = 0i64;
let mut t_41: i64 = 0i64;
let mut r_42: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
t_0 = a1.f_0.clone();
t_1 = __nm_bofs(((t_0) as i128));
t_2 = k_strata_kernel_ledger_HOUR_MS_ed349da0(0u8);
t_3 = __nm_bofs(((t_2) as i128));
t_4 = k_std_int_div_euclid_e279a2e8_u(t_1, t_3);
if (((__nm_blt(t_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_5 = ((__nm_btos(t_4)) as i64);
t_6 = k_strata_kernel_ledger_HOUR_MS_ed349da0(0u8);
t_7 = (x_5).wrapping_mul(t_6);
r_42 = Tstrata_types_Timestamp { f_0: t_7 };
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
t_8 = a1.f_0.clone();
t_9 = __nm_bofs(((t_8) as i128));
t_10 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_11 = __nm_bofs(((t_10) as i128));
t_12 = k_std_int_div_euclid_e279a2e8_u(t_9, t_11);
if (((__nm_blt(t_12.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_12.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_13 = ((__nm_btos(t_12)) as i64);
t_14 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_15 = (x_13).wrapping_mul(t_14);
r_42 = Tstrata_types_Timestamp { f_0: t_15 };
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
t_16 = a1.f_0.clone();
t_17 = __nm_bofs(((t_16) as i128));
t_18 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_19 = __nm_bofs(((t_18) as i128));
t_20 = k_std_int_div_euclid_e279a2e8_u(t_17, t_19);
if (((__nm_blt(t_20.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_20.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_21 = ((__nm_btos(t_20)) as i64);
t_22 = (x_21).wrapping_add((3u64 as i64));
t_23 = __nm_bofs(((t_22) as i128));
t_24 = Big::S(7i64);
t_25 = k_std_int_rem_euclid_cb15806e_u(t_23, t_24);
if (((__nm_blt(t_25.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_25.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_26 = ((__nm_btos(t_25)) as i64);
t_27 = (x_21).wrapping_sub(x_26);
t_28 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_29 = (t_27).wrapping_mul(t_28);
r_42 = Tstrata_types_Timestamp { f_0: t_29 };
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
t_30 = a1.f_0.clone();
t_31 = __nm_bofs(((t_30) as i128));
t_32 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_33 = __nm_bofs(((t_32) as i128));
t_34 = k_std_int_div_euclid_e279a2e8_u(t_31, t_33);
if (((__nm_blt(t_34.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_34.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.period_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_35 = ((__nm_btos(t_34)) as i64);
x_36 = k_strata_kernel_ledger_civil_month_40a95737(x_35);
t_37 = x_36.f_0.clone();
t_38 = x_36.f_1.clone();
t_39 = k_strata_kernel_ledger_days_from_civil_6236a38d_u(t_37, t_38, (1u64 as i64));
t_40 = k_strata_kernel_ledger_DAY_MS_ae0986df(0u8);
t_41 = (t_39).wrapping_mul(t_40);
r_42 = Tstrata_types_Timestamp { f_0: t_41 };
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_ledger_pool_declared_83f7135b_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerPoolName) -> u8 {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_3 = v_1.f_1.clone();
r_4 = k_std_map_has_b0354769_u(t_2, t_3, a1);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<Vec<Tstrata_types_LedgerPoolName>> { k_strata_kernel_ledger_pool_tree_a1314f42_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>>>) };
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
let mut t_2: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut v_4: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut x_21: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_22: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_25: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_30: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut v_31: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_32: u8 = 0u8;
let mut t_35: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>);
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_40: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_41: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_42: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
t_2 = cp_1.f_15.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_3 = Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
r_42 = { let mut __t = t_3; let __v = a0; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_4 = __f0.clone();
t_5 = Big::S(0i64);
t_6 = Big::S(1i64);
t_7 = v_4.f_1.clone();
t_8 = k_std_map_size_25989d45(t_7);
t_9 = __nm_badd(t_6, t_8);
x_10 = k_std_array_range_b5e8a0dd_u(t_5, t_9);
t_11 = Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
t_12 = { let mut __t = t_11; let __v = a0; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
t_13 = t_12;
t_15 = 0u64;
t_16 = (x_10.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_10[__nm_ix(t_15)].clone();
t_18 = __nm_bofu((((t_13.len() as u64)) as u128));
t_19 = __nm_blt(t_14.clone(), t_18);
if (t_19) != 0 {
t_20 = __nm_bofu((((t_13.len() as u64)) as u128));
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_14.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.pool_tree", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_21 = t_13[__nm_ix(((__nm_btos(t_14)) as u64))].clone();
t_22 = v_4.f_1.clone();
t_23 = k_std_map_entries_e2bdb017(t_22);
t_24 = t_13;
t_26 = 0u64;
t_27 = (t_23.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_23[__nm_ix(t_26)].clone();
t_29 = t_25.f_1.clone();
t_30 = t_29.f_2.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
r_32 = 0u8;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_31 = __f0.clone();
r_32 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_31, x_21.clone());
}
_ => {
__nm_trap();
}
}
}
t_35 = { let __c0 = t_25.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_tree_a1314f42_l_33(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_36 = k_std_array_any_30dea2ad_u(t_35, t_24.clone());
t_37 = ((t_36) ^ (1u8));
t_38 = ((r_32) & (t_37));
if (t_38) != 0 {
t_39 = t_25.f_0.clone();
r_40 = { let mut __t = t_24; let __v = t_39; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
} else {
r_40 = t_24;
}
t_24 = r_40;
t_26 = (t_26).wrapping_add(1u64);
}
r_41 = t_24;
} else {
r_41 = t_13;
}
t_13 = r_41;
t_15 = (t_15).wrapping_add(1u64);
}
r_42 = t_13;
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_l_33(mut cp_34: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> u8 {
return k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a0, cp_34);
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerPoolName) -> Arc<Vec<Tstrata_types_LedgerPoolName>> {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut v_2: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_12: Big = Big::default();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut x_19: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_20: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_21: Arc<Vec<Tstd_Tuple2_44ac1e82>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_23: Tstd_Tuple2_44ac1e82 = Tstd_Tuple2_44ac1e82::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_27: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut t_28: Tstd_Option_be921c6a = Tstd_Option_be921c6a::__nm_zero();
let mut v_29: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_30: u8 = 0u8;
let mut t_33: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>);
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_38: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_39: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut r_40: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
t_1 = Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
r_40 = { let mut __t = t_1; let __v = a1; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_2 = __f0.clone();
t_3 = Big::S(0i64);
t_4 = Big::S(1i64);
t_5 = v_2.f_1.clone();
t_6 = k_std_map_size_25989d45(t_5);
t_7 = __nm_badd(t_4, t_6);
x_8 = k_std_array_range_b5e8a0dd_u(t_3, t_7);
t_9 = Arc::new(Vec::<Tstrata_types_LedgerPoolName>::new());
t_10 = { let mut __t = t_9; let __v = a1; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
t_11 = t_10;
t_13 = 0u64;
t_14 = (x_8.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = x_8[__nm_ix(t_13)].clone();
t_16 = __nm_bofu((((t_11.len() as u64)) as u128));
t_17 = __nm_blt(t_12.clone(), t_16);
if (t_17) != 0 {
t_18 = __nm_bofu((((t_11.len() as u64)) as u128));
if (((__nm_blt(t_12.clone(), Big::S(0i64))) | (__nm_ble(t_18, t_12.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.pool_tree", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_19 = t_11[__nm_ix(((__nm_btos(t_12)) as u64))].clone();
t_20 = v_2.f_1.clone();
t_21 = k_std_map_entries_e2bdb017(t_20);
t_22 = t_11;
t_24 = 0u64;
t_25 = (t_21.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.ledger.pool_tree");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_21[__nm_ix(t_24)].clone();
t_27 = t_23.f_1.clone();
t_28 = t_27.f_2.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_be921c6a::C0 => {
r_30 = 0u8;
}
__nm_Tstd_Option_be921c6a::C1(__f0) => {
v_29 = __f0.clone();
r_30 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(v_29, x_19.clone());
}
_ => {
__nm_trap();
}
}
}
t_33 = { let __c0 = t_23.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> u8 { k_strata_kernel_ledger_pool_tree_a1314f42_u_l_31(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> u8>) };
t_34 = k_std_array_any_30dea2ad_u(t_33, t_22.clone());
t_35 = ((t_34) ^ (1u8));
t_36 = ((r_30) & (t_35));
if (t_36) != 0 {
t_37 = t_23.f_0.clone();
r_38 = { let mut __t = t_22; let __v = t_37; __nm_push("strata.kernel.ledger.pool_tree", &mut __t, __v); __t };
} else {
r_38 = t_22;
}
t_22 = r_38;
t_24 = (t_24).wrapping_add(1u64);
}
r_39 = t_22;
} else {
r_39 = t_11;
}
t_11 = r_39;
t_13 = (t_13).wrapping_add(1u64);
}
r_40 = t_11;
}
_ => {
__nm_trap();
}
}
}
return r_40;
}

pub fn k_strata_kernel_ledger_pool_tree_a1314f42_u_l_31(mut cp_32: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerPoolName) -> u8 {
return k_strata_types_LedgerPoolName_eq_c1f66e0f_u(a0, cp_32);
}

pub fn k_strata_kernel_ledger_post_2c275c46(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPostingRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7> { k_strata_kernel_ledger_post_2c275c46_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPostingRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7>>) };
}

pub fn k_strata_kernel_ledger_post_2c275c46_l_0(mut cp_5: Tstrata_types_State, mut a0: Tstrata_types_LedgerPostingRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_e2eba7b7 { k_strata_kernel_ledger_post_2c275c46_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7>) };
}

pub fn k_strata_kernel_ledger_post_2c275c46_l_1(mut cp_2: Tstrata_types_State, mut cp_4: Tstrata_types_LedgerPostingRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_3: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
t_3 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
return k_strata_kernel_ledger_post_after_999b81e7_u(cp_2, t_3, cp_4, a0);
}

pub fn k_strata_kernel_ledger_post_2c275c46_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerPostingRequest, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
return k_strata_kernel_ledger_post_after_999b81e7_u(a0, t_0, a1, a2);
}

pub fn k_strata_kernel_ledger_post_after_999b81e7_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerPostingRequest, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return k_strata_kernel_ledger_post_in_4e9ada9d_u(a0, a1, a2, t_0, a3);
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u(mut a0: Tstrata_types_State, mut a1: Arc<Vec<Tstrata_types_DeltaOp>>, mut a2: Tstrata_types_LedgerPostingRequest, mut a3: Tstd_Option_ac72a09a, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_e2eba7b7 {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_7: i64 = 0i64;
let mut x_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_14: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_18: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_25: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_34: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_35: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_36: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_44: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_45: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_46: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_47: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_49: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_50: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_51: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: u8 = 0u8;
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: u8 = 0u8;
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_67: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_68: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_69: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_70: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_71: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_73: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: u8 = 0u8;
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: u8 = 0u8;
let mut r_79: u8 = 0u8;
let mut v_80: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut r_81: u8 = 0u8;
let mut t_82: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut r_83: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_84: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_85: u8 = 0u8;
let mut t_86: i64 = 0i64;
let mut t_87: Big = Big::default();
let mut t_88: Big = Big::default();
let mut t_89: u8 = 0u8;
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: i64 = 0i64;
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_99: i64 = 0i64;
let mut t_100: Big = Big::default();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: i64 = 0i64;
let mut t_105: Big = Big::default();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Big = Big::default();
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: u8 = 0u8;
let mut t_115: Big = Big::default();
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Big = Big::default();
let mut t_118: u8 = 0u8;
let mut t_119: u8 = 0u8;
let mut t_120: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_121: Big = Big::default();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut t_128: u8 = 0u8;
let mut t_129: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Arc<str> = Arc::<str>::from("");
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_134: Big = Big::default();
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Big = Big::default();
let mut t_137: u8 = 0u8;
let mut t_138: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_139: Big = Big::default();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: Arc<str> = Arc::<str>::from("");
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: u8 = 0u8;
let mut t_147: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_148: Big = Big::default();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Arc<str> = Arc::<str>::from("");
let mut t_151: Arc<str> = Arc::<str>::from("");
let mut t_152: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_153: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_154: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_155: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut x_156: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_157: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_158: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_159: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_160: u64 = 0u64;
let mut t_161: u64 = 0u64;
let mut v_163: Arc<str> = Arc::<str>::from("");
let mut v_164: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_165: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_166: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_167: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_168: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_169: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_170: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_171: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_172: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_173: Arc<str> = Arc::<str>::from("");
let mut v_174: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_175: u64 = 0u64;
let mut v_176: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_177: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_178: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_179: u8 = 0u8;
let mut r_180: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_181: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut v_182: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_183: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_184: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_185: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_186: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_187: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_188: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut x_189: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_190: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_191: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_192: u8 = 0u8;
let mut t_193: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut v_194: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_195: Tstrata_types_Result_480696e4 = Tstrata_types_Result_480696e4::__nm_zero();
let mut v_196: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_197: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut r_198: Tstrata_types_Result_480696e4 = Tstrata_types_Result_480696e4::__nm_zero();
let mut v_199: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_200: Tstd_Option_3b8476c3 = Tstd_Option_3b8476c3::__nm_zero();
let mut v_201: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_202: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_203: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_204: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_205: u64 = 0u64;
let mut t_206: u64 = 0u64;
let mut v_208: Arc<str> = Arc::<str>::from("");
let mut v_209: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_210: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_211: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_212: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_213: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_214: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_215: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_216: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_217: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_218: Arc<str> = Arc::<str>::from("");
let mut v_219: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_220: u64 = 0u64;
let mut v_221: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_222: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut v_223: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_224: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_225: u8 = 0u8;
let mut t_226: Arc<str> = Arc::<str>::from("");
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: u8 = 0u8;
let mut t_229: u8 = 0u8;
let mut r_230: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_231: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_232: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_233: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_234: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_235: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_236: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_237: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_238: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_239: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_240: u64 = 0u64;
let mut t_241: u8 = 0u8;
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_244: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_245: u8 = 0u8;
let mut t_246: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_247: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_248: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_249: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_250: u64 = 0u64;
let mut t_251: u64 = 0u64;
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: u8 = 0u8;
let mut r_256: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_257: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut r_258: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut v_259: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_260: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut t_261: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_262: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut v_263: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_264: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut r_265: Tstrata_types_Result_dbc2092e = Tstrata_types_Result_dbc2092e::__nm_zero();
let mut v_266: Tstd_Option_7a827052 = Tstd_Option_7a827052::__nm_zero();
let mut t_267: Tstd_Option_3b8476c3 = Tstd_Option_3b8476c3::__nm_zero();
let mut v_268: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_269: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_270: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_271: u8 = 0u8;
let mut t_272: Arc<str> = Arc::<str>::from("");
let mut t_273: Arc<str> = Arc::<str>::from("");
let mut t_274: u8 = 0u8;
let mut t_275: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_276: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_277: u64 = 0u64;
let mut r_278: u8 = 0u8;
let mut v_279: u64 = 0u64;
let mut t_280: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_281: u64 = 0u64;
let mut r_282: u8 = 0u8;
let mut r_283: u8 = 0u8;
let mut t_284: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_285: Arc<str> = Arc::<str>::from("");
let mut r_286: u8 = 0u8;
let mut v_287: Arc<str> = Arc::<str>::from("");
let mut v_288: Arc<str> = Arc::<str>::from("");
let mut r_289: u8 = 0u8;
let mut r_290: u8 = 0u8;
let mut t_291: u8 = 0u8;
let mut t_292: u8 = 0u8;
let mut t_293: u8 = 0u8;
let mut t_294: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_295: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_296: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_297: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Arc<str> = Arc::<str>::from("");
let mut t_300: Arc<str> = Arc::<str>::from("");
let mut t_301: u64 = 0u64;
let mut t_302: Big = Big::default();
let mut t_303: Arc<str> = Arc::<str>::from("");
let mut t_304: Arc<str> = Arc::<str>::from("");
let mut t_305: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_306: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_307: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut t_308: Tstd_Option_3b8476c3 = Tstd_Option_3b8476c3::__nm_zero();
let mut t_309: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_310: Arc<str> = Arc::<str>::from("");
let mut t_311: Arc<str> = Arc::<str>::from("");
let mut t_312: Arc<str> = Arc::<str>::from("");
let mut t_313: u64 = 0u64;
let mut t_314: Big = Big::default();
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Arc<str> = Arc::<str>::from("");
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_319: Tstrata_types_Result_edcafb61 = Tstrata_types_Result_edcafb61::__nm_zero();
let mut r_320: Tstrata_types_Result_edcafb61 = Tstrata_types_Result_edcafb61::__nm_zero();
let mut v_321: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_322: Tstrata_types_Result_edcafb61 = Tstrata_types_Result_edcafb61::__nm_zero();
let mut r_323: Tstrata_types_Result_edcafb61 = Tstrata_types_Result_edcafb61::__nm_zero();
let mut v_324: Tstd_Option_3b8476c3 = Tstd_Option_3b8476c3::__nm_zero();
let mut t_325: Arc<str> = Arc::<str>::from("");
let mut t_326: Arc<str> = Arc::<str>::from("");
let mut t_327: Arc<str> = Arc::<str>::from("");
let mut t_328: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_329: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_330: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_331: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_332: i64 = 0i64;
let mut x_333: i64 = 0i64;
let mut v_334: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_335: u64 = 0u64;
let mut x_336: u64 = 0u64;
let mut t_337: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_338: u64 = 0u64;
let mut t_339: u8 = 0u8;
let mut t_340: u8 = 0u8;
let mut t_341: u8 = 0u8;
let mut t_342: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_343: Big = Big::default();
let mut t_344: Arc<str> = Arc::<str>::from("");
let mut t_345: Arc<str> = Arc::<str>::from("");
let mut t_346: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_347: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_348: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut x_349: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_350: Big = Big::default();
let mut t_351: Big = Big::default();
let mut x_352: Big = Big::default();
let mut t_353: i64 = 0i64;
let mut t_354: Big = Big::default();
let mut t_355: u8 = 0u8;
let mut t_356: Big = Big::default();
let mut t_357: i64 = 0i64;
let mut t_358: Big = Big::default();
let mut t_359: Big = Big::default();
let mut t_360: u8 = 0u8;
let mut t_361: u8 = 0u8;
let mut t_362: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_363: i64 = 0i64;
let mut t_364: Big = Big::default();
let mut t_365: Arc<str> = Arc::<str>::from("");
let mut t_366: Arc<str> = Arc::<str>::from("");
let mut t_367: Arc<str> = Arc::<str>::from("");
let mut t_368: i64 = 0i64;
let mut t_369: Big = Big::default();
let mut t_370: Arc<str> = Arc::<str>::from("");
let mut t_371: Arc<str> = Arc::<str>::from("");
let mut t_372: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_373: i64 = 0i64;
let mut t_374: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_375: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_376: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_377: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_378: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_379: u8 = 0u8;
let mut t_380: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_381: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_382: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_383: Tstd_Option_93418ad5 = Tstd_Option_93418ad5::__nm_zero();
let mut t_384: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut x_385: Tstrata_kernel_ledger_Limits = Tstrata_kernel_ledger_Limits::__nm_zero();
let mut t_386: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_387: i64 = 0i64;
let mut t_388: u8 = 0u8;
let mut t_389: u8 = 0u8;
let mut t_390: u8 = 0u8;
let mut t_391: u8 = 0u8;
let mut t_392: u8 = 0u8;
let mut t_393: u8 = 0u8;
let mut t_394: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_395: Big = Big::default();
let mut t_396: Arc<str> = Arc::<str>::from("");
let mut t_397: Arc<str> = Arc::<str>::from("");
let mut t_398: Arc<str> = Arc::<str>::from("");
let mut t_399: Big = Big::default();
let mut t_400: Arc<str> = Arc::<str>::from("");
let mut t_401: Arc<str> = Arc::<str>::from("");
let mut t_402: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_403: Big = Big::default();
let mut t_404: Arc<str> = Arc::<str>::from("");
let mut t_405: Arc<str> = Arc::<str>::from("");
let mut t_406: Big = Big::default();
let mut t_407: Arc<str> = Arc::<str>::from("");
let mut t_408: Arc<str> = Arc::<str>::from("");
let mut t_409: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_410: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_411: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_412: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_413: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_414: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_415: i64 = 0i64;
let mut t_416: u8 = 0u8;
let mut t_417: u8 = 0u8;
let mut t_418: u8 = 0u8;
let mut t_419: u8 = 0u8;
let mut t_420: u8 = 0u8;
let mut t_421: u8 = 0u8;
let mut t_422: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_423: Big = Big::default();
let mut t_424: Arc<str> = Arc::<str>::from("");
let mut t_425: Arc<str> = Arc::<str>::from("");
let mut t_426: Arc<str> = Arc::<str>::from("");
let mut t_427: Big = Big::default();
let mut t_428: Arc<str> = Arc::<str>::from("");
let mut t_429: Arc<str> = Arc::<str>::from("");
let mut t_430: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_431: Big = Big::default();
let mut t_432: Arc<str> = Arc::<str>::from("");
let mut t_433: Arc<str> = Arc::<str>::from("");
let mut t_434: Big = Big::default();
let mut t_435: Arc<str> = Arc::<str>::from("");
let mut t_436: Arc<str> = Arc::<str>::from("");
let mut t_437: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_438: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_439: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_440: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_441: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_442: u8 = 0u8;
let mut t_443: u8 = 0u8;
let mut t_444: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_445: u64 = 0u64;
let mut r_446: u8 = 0u8;
let mut t_447: u8 = 0u8;
let mut t_448: u8 = 0u8;
let mut x_449: u8 = 0u8;
let mut t_450: Tstd_Option_f4e579db = Tstd_Option_f4e579db::__nm_zero();
let mut v_451: Tstd_Tuple2_5da6abea = Tstd_Tuple2_5da6abea::__nm_zero();
let mut v_452: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_453: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut t_454: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_455: u64 = 0u64;
let mut x_456: u64 = 0u64;
let mut t_457: Big = Big::default();
let mut t_458: Big = Big::default();
let mut x_459: Big = Big::default();
let mut t_460: Big = Big::default();
let mut t_461: u8 = 0u8;
let mut r_462: Big = Big::default();
let mut x_463: u64 = 0u64;
let mut t_464: u64 = 0u64;
let mut t_465: u8 = 0u8;
let mut t_466: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_467: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_468: Arc<str> = Arc::<str>::from("");
let mut t_469: Arc<str> = Arc::<str>::from("");
let mut t_470: Arc<str> = Arc::<str>::from("");
let mut t_471: Big = Big::default();
let mut t_472: Arc<str> = Arc::<str>::from("");
let mut t_473: Arc<str> = Arc::<str>::from("");
let mut t_474: Arc<str> = Arc::<str>::from("");
let mut t_475: u64 = 0u64;
let mut t_476: Big = Big::default();
let mut t_477: Arc<str> = Arc::<str>::from("");
let mut t_478: Arc<str> = Arc::<str>::from("");
let mut t_479: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_480: Big = Big::default();
let mut t_481: Arc<str> = Arc::<str>::from("");
let mut t_482: Arc<str> = Arc::<str>::from("");
let mut t_483: Tstrata_types_LedgerPeriod = Tstrata_types_LedgerPeriod::__nm_zero();
let mut r_484: Arc<str> = Arc::<str>::from("");
let mut t_485: Arc<str> = Arc::<str>::from("");
let mut t_486: Arc<str> = Arc::<str>::from("");
let mut t_487: u64 = 0u64;
let mut t_488: Big = Big::default();
let mut t_489: Arc<str> = Arc::<str>::from("");
let mut t_490: Arc<str> = Arc::<str>::from("");
let mut t_491: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_492: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_493: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_494: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_495: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_496: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_497: Arc<Vec<Tstrata_types_LedgerPeriod>> = Arc::new(Vec::new());
let mut t_514: Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal> = (Arc::new(|_p0: Tstrata_types_LedgerPeriod| -> Tstrata_types_LedgerPeriodTotal { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal>);
let mut t_515: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_516: u64 = 0u64;
let mut t_517: u64 = 0u64;
let mut x_519: Arc<Vec<Tstrata_types_LedgerPeriodTotal>> = Arc::new(Vec::new());
let mut t_520: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_521: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_522: Tstd_Option_28ed1865 = Tstd_Option_28ed1865::__nm_zero();
let mut v_523: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_524: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_525: Tstrata_types_LedgerExpiry = Tstrata_types_LedgerExpiry::__nm_zero();
let mut v_526: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_527: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut v_528: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_529: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_530: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut t_531: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_532: Arc<Vec<Tstrata_types_LedgerBucket>> = Arc::new(Vec::new());
let mut r_533: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut x_534: Tstd_Option_3b775134 = Tstd_Option_3b775134::__nm_zero();
let mut t_535: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_536: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_537: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut x_538: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_539: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_540: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_541: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_542: u64 = 0u64;
let mut x_543: Arc<str> = Arc::<str>::from("");
let mut t_544: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_545: Arc<str> = Arc::<str>::from("");
let mut t_546: Arc<str> = Arc::<str>::from("");
let mut t_547: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_548: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_549: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_550: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_551: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_552: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_553: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_554: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_555: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut x_556: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_557: u64 = 0u64;
let mut t_558: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_559: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_560: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_561: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_562: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_563: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_564: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_565: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_566: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_567: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_568: Arc<str> = Arc::<str>::from("");
let mut x_569: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut t_570: Big = Big::default();
let mut t_571: Arc<str> = Arc::<str>::from("");
let mut t_572: Arc<str> = Arc::<str>::from("");
let mut t_573: Arc<str> = Arc::<str>::from("");
let mut t_574: Big = Big::default();
let mut t_575: Arc<str> = Arc::<str>::from("");
let mut t_576: Arc<str> = Arc::<str>::from("");
let mut t_577: Arc<str> = Arc::<str>::from("");
let mut t_578: Big = Big::default();
let mut t_579: Arc<str> = Arc::<str>::from("");
let mut t_580: Arc<str> = Arc::<str>::from("");
let mut t_581: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_582: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_583: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_584: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_585: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_586: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_587: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut t_588: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_589: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_590: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_591: Arc<Vec<Tstrata_types_EventBody>> = Arc::new(Vec::new());
let mut t_592: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_593: Tstrata_types_LedgerPostingResult = Tstrata_types_LedgerPostingResult::__nm_zero();
let mut t_594: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut v_595: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_596: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_597: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_598: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_599: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_600: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_601: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_602: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_603: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_604: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_605: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_606: Tstrata_kernel_ledger_Posted = Tstrata_kernel_ledger_Posted::__nm_zero();
let mut r_607: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_608: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_609: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_610: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_611: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_612: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_613: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_614: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_615: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_616: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_617: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_618: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut v_619: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_620: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_621: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
let mut r_622: Tstrata_types_Result_e2eba7b7 = Tstrata_types_Result_e2eba7b7::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_1, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_622 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = a2.f_6.clone();
x_5 = k_strata_kernel_ledger_scope_text_dc8db58d(t_4);
t_6 = a2.f_2.clone();
x_7 = t_6.f_0.clone();
x_8 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_9 = v_3.f_5.clone();
t_10 = a2.f_1.clone();
t_11 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_9, t_10);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_14 = a2.f_1.clone();
t_15 = t_14.f_0.clone();
t_16 = __nm_cat(&*(Arc::<str>::from("the tenant declares no ledger unit ")), &*(t_15));
t_17 = k_strata_kernel_ledger_refused_831dfb7b_u(x_8, t_13, Arc::<str>::from("ledger:unknown-unit"), t_16);
r_621 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_17)) };
} else {
t_18 = a2.f_1.clone();
t_19 = t_18.f_0.clone();
t_20 = __nm_cat(&*(Arc::<str>::from("unit ")), &*(t_19));
t_21 = __nm_cat(&*(t_20), &*(Arc::<str>::from(" is declared")));
t_22 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:unit"), t_21);
x_23 = { let mut __t = x_8; let __v = t_22; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_24 = a2.f_0.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_27 = v_3.f_6.clone();
t_28 = k_std_map_has_364f4ccb_u(t_26, t_27, v_25.clone());
t_29 = ((t_28) ^ (1u8));
if (t_29) != 0 {
t_30 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_31 = v_25.f_0.clone();
t_32 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_31));
t_33 = k_strata_kernel_ledger_refused_831dfb7b_u(x_23.clone(), t_30, Arc::<str>::from("ledger:unknown-owner"), t_32);
r_34 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_33)) };
} else {
r_34 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_44 = r_34;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_35 = __f0.clone();
t_36 = v_3.f_5.clone();
t_37 = k_strata_kernel_ledger_pool_declared_83f7135b_u(t_36, v_35.clone());
t_38 = ((t_37) ^ (1u8));
if (t_38) != 0 {
t_39 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_40 = v_35.f_0.clone();
t_41 = __nm_cat(&*(Arc::<str>::from("the tenant declares no ledger pool ")), &*(t_40));
t_42 = k_strata_kernel_ledger_refused_831dfb7b_u(x_23.clone(), t_39, Arc::<str>::from("ledger:unknown-owner"), t_41);
r_43 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_42)) };
} else {
r_43 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
x_45 = r_44;
{ let __nm_s = x_45;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_46 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:owner"), Arc::<str>::from("the owner exists"));
x_47 = { let mut __t = x_23; let __v = t_46; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_48 = a2.f_0.clone();
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_49 = __f0.clone();
t_50 = a4.f_1.clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_67 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_67 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_51 = __f0.clone();
t_52 = a2.f_4.clone();
t_53 = __nm_seq(&*(t_52), &*(Arc::<str>::from("adjust")));
t_54 = a2.f_4.clone();
t_55 = __nm_seq(&*(t_54), &*(Arc::<str>::from("reverse")));
t_56 = ((t_53) | (t_55));
t_57 = k_strata_types_PrincipalId_eq_f32e258b_u(v_49, v_51.clone());
t_58 = ((t_56) & (t_57));
if (t_58) != 0 {
t_59 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C25) };
t_60 = v_51.f_0.clone();
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" does not post an ")));
t_62 = a2.f_4.clone();
t_63 = __nm_cat(&*(t_61), &*(t_62));
t_64 = __nm_cat(&*(t_63), &*(Arc::<str>::from(" to their own account")));
t_65 = k_strata_kernel_ledger_refused_831dfb7b_u(x_47.clone(), t_59, Arc::<str>::from("ledger:self_action"), t_64);
r_66 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_65)) };
} else {
r_66 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_68 = __f0.clone();
r_69 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
_ => {
__nm_trap();
}
}
}
x_70 = r_69;
{ let __nm_s = x_70;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_71 = a2.f_0.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
v_72 = __f0.clone();
t_73 = a4.f_1.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_79 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_79 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_74 = __f0.clone();
t_75 = a2.f_4.clone();
t_76 = __nm_seq(&*(t_75), &*(Arc::<str>::from("adjust")));
t_77 = a2.f_4.clone();
t_78 = __nm_seq(&*(t_77), &*(Arc::<str>::from("reverse")));
r_79 = ((t_76) | (t_78));
}
_ => {
__nm_trap();
}
}
}
r_81 = r_79;
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
v_80 = __f0.clone();
r_81 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_81) != 0 {
t_82 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:self_action"), Arc::<str>::from("the actor does not correct their own account"));
r_83 = { let mut __t = x_47; let __v = t_82; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
} else {
r_83 = x_47;
}
x_84 = r_83;
t_85 = (((x_7) == ((0u64 as i64))) as u8);
t_86 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_87 = __nm_bofs(((t_86) as i128));
t_88 = __nm_bofs(((x_7) as i128));
t_89 = __nm_blt(t_87, t_88);
t_90 = __nm_bofs(((x_7) as i128));
t_91 = Big::S(0i64);
t_92 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_93 = __nm_bofs(((t_92) as i128));
t_94 = __nm_bsub(t_91, t_93);
t_95 = __nm_blt(t_90, t_94);
t_96 = ((t_89) | (t_95));
t_97 = ((t_85) | (t_96));
if (t_97) != 0 {
t_98 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_99 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_100 = __nm_bofs(((t_99) as i128));
t_101 = __nm_bdec(t_100);
t_102 = __nm_cat(&*(Arc::<str>::from("an amount is a whole number from -")), &*(t_101));
t_103 = __nm_cat(&*(t_102), &*(Arc::<str>::from(" to ")));
t_104 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_105 = __nm_bofs(((t_104) as i128));
t_106 = __nm_bdec(t_105);
t_107 = __nm_cat(&*(t_103), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(" other than 0, not ")));
t_109 = __nm_bofs(((x_7) as i128));
t_110 = __nm_bdec(t_109);
t_111 = __nm_cat(&*(t_108), &*(t_110));
t_112 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_98, Arc::<str>::from("ledger:invalid-amount"), t_111);
r_616 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_112)) };
} else {
t_113 = a2.f_3.clone();
t_114 = __nm_seq(&*(t_113), &*(Arc::<str>::from("")));
t_115 = k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(0u8);
t_116 = a2.f_3.clone();
t_117 = __nm_bofu(((__nm_sblen(&*(t_116))) as u128));
t_118 = __nm_blt(t_115, t_117);
t_119 = ((t_114) | (t_118));
if (t_119) != 0 {
t_120 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_121 = k_strata_kernel_limits_MAX_LEDGER_KEY_BYTE_4c59122c(0u8);
t_122 = __nm_bdec(t_121);
t_123 = __nm_cat(&*(Arc::<str>::from("an idempotency key is 1 to ")), &*(t_122));
t_124 = __nm_cat(&*(t_123), &*(Arc::<str>::from(" bytes")));
t_125 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_120, Arc::<str>::from("ledger:invalid-key"), t_124);
r_615 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_125)) };
} else {
t_126 = a2.f_3.clone();
t_127 = k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(0u8);
t_128 = k_std_str_starts_with_27c40306_u(t_126, t_127);
if (t_128) != 0 {
t_129 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_130 = k_strata_kernel_ledger_expiry_EXPIRY_KEY_P_1dec9a23(0u8);
t_131 = __nm_cat(&*(Arc::<str>::from("the key prefix ")), &*(t_130));
t_132 = __nm_cat(&*(t_131), &*(Arc::<str>::from(" belongs to the expiry of credits")));
t_133 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_129, Arc::<str>::from("ledger:invalid-key"), t_132);
r_614 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_133)) };
} else {
t_134 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_135 = a2.f_4.clone();
t_136 = __nm_bofu(((__nm_sblen(&*(t_135))) as u128));
t_137 = __nm_blt(t_134, t_136);
if (t_137) != 0 {
t_138 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_139 = k_strata_kernel_limits_MAX_LEDGER_REASON_B_be5c5555(0u8);
t_140 = __nm_bdec(t_139);
t_141 = __nm_cat(&*(Arc::<str>::from("a reason is at most ")), &*(t_140));
t_142 = __nm_cat(&*(t_141), &*(Arc::<str>::from(" bytes")));
t_143 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_138, Arc::<str>::from("ledger:invalid-reason"), t_142);
r_613 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_143)) };
} else {
t_144 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_145 = __nm_bofu(((__nm_sblen(&*(x_5.clone()))) as u128));
t_146 = __nm_blt(t_144, t_145);
if (t_146) != 0 {
t_147 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_148 = k_strata_kernel_limits_MAX_LEDGER_SCOPE_BY_939cca11(0u8);
t_149 = __nm_bdec(t_148);
t_150 = __nm_cat(&*(Arc::<str>::from("a scope is at most ")), &*(t_149));
t_151 = __nm_cat(&*(t_150), &*(Arc::<str>::from(" bytes")));
t_152 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84, t_147, Arc::<str>::from("ledger:invalid-scope"), t_151);
r_612 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_152)) };
} else {
t_153 = v_3.f_0.clone();
t_154 = a2.f_0.clone();
t_155 = a2.f_1.clone();
x_156 = k_strata_kernel_ledger_account_id_baae09fe_u(t_153, t_154, t_155, x_5.clone());
t_157 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C0) };
t_158 = t_157;
t_160 = 0u64;
t_161 = (a1.len() as u64);
'l_L_162: loop {
__nm_tick("strata.kernel.ledger.post_in");
if ((((t_160) >= (t_161)) as u8)) != 0 {
break 'l_L_162;
} else {
}
t_159 = a1[__nm_ix(t_160)].clone();
{ let __nm_s = t_159;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_163 = __f0.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_164 = __f0.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_167 = __f0.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_170 = __f0.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_171 = __f0.clone();
v_172 = __f1.clone();
v_173 = __f2.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_174 = __f0.clone();
v_175 = __f1.clone();
r_188 = t_158;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_176 = __f0.clone();
{ let __nm_s = v_176;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_177 = __f0.clone();
t_178 = v_177.f_0.clone();
t_179 = k_strata_types_LedgerAccountId_eq_9271b7db_u(t_178, x_156.clone());
if (t_179) != 0 {
r_180 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(v_177)) };
} else {
r_180 = t_158;
}
r_186 = r_180;
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_181 = __f0.clone();
r_186 = t_158;
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_182 = __f0.clone();
r_186 = t_158;
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_183 = __f0.clone();
v_184 = __f1.clone();
v_185 = __f2.clone();
r_186 = t_158;
}
_ => {
__nm_trap();
}
}
}
r_188 = r_186;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_187 = __f0.clone();
r_188 = t_158;
}
_ => {
__nm_trap();
}
}
}
t_158 = r_188;
t_160 = (t_160).wrapping_add(1u64);
}
x_189 = t_158;
{ let __nm_s = x_189;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_190 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_156.clone())) };
t_191 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_190);
{ let __nm_s = t_191;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_192 = __f0.clone();
t_193 = k_strata_kernel_ledger_header_1054e0dd_u(v_3.clone(), x_156.clone());
r_195 = Tstrata_types_Result_480696e4 { v: Arc::new(__nm_Tstrata_types_Result_480696e4::C0(t_193)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_194 = __f0.clone();
r_195 = Tstrata_types_Result_480696e4 { v: Arc::new(__nm_Tstrata_types_Result_480696e4::C1(v_194)) };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_195;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_196 = __f0.clone();
t_197 = Tstd_Option_ddb9eb7d { v: Arc::new(__nm_Tstd_Option_ddb9eb7d::C1(v_196)) };
r_198 = Tstrata_types_Result_480696e4 { v: Arc::new(__nm_Tstrata_types_Result_480696e4::C0(t_197)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_198;
match &*__nm_s.v {
__nm_Tstrata_types_Result_480696e4::C0(__f0) => {
v_199 = __f0.clone();
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_200 = Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C0) };
r_323 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(t_200)) };
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_201 = __f0.clone();
t_202 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_203 = t_202;
t_205 = 0u64;
t_206 = (a1.len() as u64);
'l_L_207: loop {
__nm_tick("strata.kernel.ledger.post_in");
if ((((t_205) >= (t_206)) as u8)) != 0 {
break 'l_L_207;
} else {
}
t_204 = a1[__nm_ix(t_205)].clone();
{ let __nm_s = t_203.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
{ let __nm_s = t_204;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_208 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_209 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_210 = __f0.clone();
v_211 = __f1.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_212 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_213 = __f0.clone();
v_214 = __f1.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_215 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_216 = __f0.clone();
v_217 = __f1.clone();
v_218 = __f2.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_219 = __f0.clone();
v_220 = __f1.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_221 = __f0.clone();
{ let __nm_s = v_221;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_222 = __f0.clone();
r_235 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_223 = __f0.clone();
t_224 = v_223.f_0.clone();
t_225 = k_strata_types_LedgerAccountId_eq_9271b7db_u(t_224, x_156.clone());
t_226 = v_223.f_3.clone();
t_227 = a2.f_3.clone();
t_228 = __nm_seq(&*(t_226), &*(t_227));
t_229 = ((t_225) & (t_228));
if (t_229) != 0 {
r_230 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_223)) };
} else {
r_230 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_235 = r_230;
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_231 = __f0.clone();
r_235 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_232 = __f0.clone();
v_233 = __f1.clone();
v_234 = __f2.clone();
r_235 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
_ => {
__nm_trap();
}
}
}
r_237 = r_235;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_236 = __f0.clone();
r_237 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
_ => {
__nm_trap();
}
}
}
r_239 = r_237;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_238 = __f0.clone();
r_239 = t_203;
}
_ => {
__nm_trap();
}
}
}
t_203 = r_239;
t_205 = (t_205).wrapping_add(1u64);
}
{ let __nm_s = t_203;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_240 = v_201.f_5.clone();
t_241 = (((0u64) < (t_240)) as u8);
if (t_241) != 0 {
t_242 = a2.f_3.clone();
t_243 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C1(x_156.clone(), t_242)) };
t_244 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_243);
{ let __nm_s = t_244;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_245 = __f0.clone();
t_246 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_3.clone(), x_156.clone());
t_247 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
t_248 = t_247;
t_250 = 0u64;
t_251 = (t_246.len() as u64);
'l_L_252: loop {
__nm_tick("strata.kernel.ledger.post_in");
if ((((t_250) >= (t_251)) as u8)) != 0 {
break 'l_L_252;
} else {
}
t_249 = t_246[__nm_ix(t_250)].clone();
{ let __nm_s = t_248.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_253 = t_249.f_3.clone();
t_254 = a2.f_3.clone();
t_255 = __nm_seq(&*(t_253), &*(t_254));
if (t_255) != 0 {
r_256 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(t_249)) };
} else {
r_256 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
}
r_258 = r_256;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_257 = __f0.clone();
r_258 = t_248;
}
_ => {
__nm_trap();
}
}
}
t_248 = r_258;
t_250 = (t_250).wrapping_add(1u64);
}
r_260 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_248)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_259 = __f0.clone();
r_260 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C1(v_259)) };
}
_ => {
__nm_trap();
}
}
}
r_262 = r_260;
} else {
t_261 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C0) };
r_262 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_261)) };
}
r_265 = r_262;
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_263 = __f0.clone();
t_264 = Tstd_Option_7a827052 { v: Arc::new(__nm_Tstd_Option_7a827052::C1(v_263)) };
r_265 = Tstrata_types_Result_dbc2092e { v: Arc::new(__nm_Tstrata_types_Result_dbc2092e::C0(t_264)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_265;
match &*__nm_s.v {
__nm_Tstrata_types_Result_dbc2092e::C0(__f0) => {
v_266 = __f0.clone();
{ let __nm_s = v_266;
match &*__nm_s.v {
__nm_Tstd_Option_7a827052::C0 => {
t_267 = Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C0) };
r_320 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(t_267)) };
}
__nm_Tstd_Option_7a827052::C1(__f0) => {
v_268 = __f0.clone();
t_269 = v_268.f_2.clone();
t_270 = a2.f_2.clone();
t_271 = k_strata_types_LedgerAmount_eq_b318c94e_u(t_269, t_270);
t_272 = v_268.f_4.clone();
t_273 = a2.f_4.clone();
t_274 = __nm_seq(&*(t_272), &*(t_273));
t_275 = v_268.f_7.clone();
{ let __nm_s = t_275;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
t_276 = a2.f_5.clone();
{ let __nm_s = t_276;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_278 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_277 = __f0.clone();
r_278 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_283 = r_278;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_279 = __f0.clone();
t_280 = a2.f_5.clone();
{ let __nm_s = t_280;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_282 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_281 = __f0.clone();
r_282 = (((v_279) == (v_281)) as u8);
}
_ => {
__nm_trap();
}
}
}
r_283 = r_282;
}
_ => {
__nm_trap();
}
}
}
t_284 = v_268.f_8.clone();
{ let __nm_s = t_284;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_286 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_285 = __f0.clone();
r_286 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_290 = r_286;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_287 = __f0.clone();
{ let __nm_s = a3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_289 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_288 = __f0.clone();
r_289 = __nm_seq(&*(v_287), &*(v_288));
}
_ => {
__nm_trap();
}
}
}
r_290 = r_289;
}
_ => {
__nm_trap();
}
}
}
t_291 = ((r_283) & (r_290));
t_292 = ((t_274) & (t_291));
t_293 = ((t_271) & (t_292));
if (t_293) != 0 {
t_294 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_295 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_296 = k_strata_kernel_ledger_balance_of_39f03729(v_201);
t_297 = Tstrata_types_LedgerPostingResult { f_0: v_268.clone(), f_1: t_296, f_2: 1u8 };
t_298 = a2.f_3.clone();
t_299 = __nm_cat(&*(Arc::<str>::from("key ")), &*(t_298));
t_300 = __nm_cat(&*(t_299), &*(Arc::<str>::from(" was recorded as entry ")));
t_301 = v_268.f_1.clone();
t_302 = __nm_bofu(((t_301) as u128));
t_303 = __nm_bdec(t_302);
t_304 = __nm_cat(&*(t_300), &*(t_303));
t_305 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:idempotency"), t_304);
t_306 = { let mut __t = x_84.clone(); let __v = t_305; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_307 = Tstrata_kernel_ledger_Posted { f_0: t_294, f_1: t_295, f_2: t_297, f_3: t_306 };
t_308 = Tstd_Option_3b8476c3 { v: Arc::new(__nm_Tstd_Option_3b8476c3::C1(t_307)) };
r_319 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C0(t_308)) };
} else {
t_309 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C16) };
t_310 = a2.f_3.clone();
t_311 = __nm_cat(&*(Arc::<str>::from("key ")), &*(t_310));
t_312 = __nm_cat(&*(t_311), &*(Arc::<str>::from(" was recorded as entry ")));
t_313 = v_268.f_1.clone();
t_314 = __nm_bofu(((t_313) as u128));
t_315 = __nm_bdec(t_314);
t_316 = __nm_cat(&*(t_312), &*(t_315));
t_317 = __nm_cat(&*(t_316), &*(Arc::<str>::from(" with another amount, reason or correction")));
t_318 = k_strata_kernel_ledger_refused_831dfb7b_u(x_84.clone(), t_309, Arc::<str>::from("ledger:idempotency-mismatch"), t_317);
r_319 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C1(t_318)) };
}
r_320 = r_319;
}
_ => {
__nm_trap();
}
}
}
r_322 = r_320;
}
__nm_Tstrata_types_Result_dbc2092e::C1(__f0) => {
v_321 = __f0.clone();
r_322 = Tstrata_types_Result_edcafb61 { v: Arc::new(__nm_Tstrata_types_Result_edcafb61::C1(v_321)) };
}
_ => {
__nm_trap();
}
}
}
r_323 = r_322;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_323;
match &*__nm_s.v {
__nm_Tstrata_types_Result_edcafb61::C0(__f0) => {
v_324 = __f0.clone();
{ let __nm_s = v_324;
match &*__nm_s.v {
__nm_Tstd_Option_3b8476c3::C0 => {
t_325 = a2.f_3.clone();
t_326 = __nm_cat(&*(Arc::<str>::from("key ")), &*(t_325));
t_327 = __nm_cat(&*(t_326), &*(Arc::<str>::from(" is new")));
t_328 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:idempotency"), t_327);
x_329 = { let mut __t = x_84; let __v = t_328; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_332 = (0u64 as i64);
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_330 = __f0.clone();
t_331 = v_330.f_4.clone();
r_332 = t_331.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
x_333 = r_332;
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_335 = 0u64;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_334 = __f0.clone();
r_335 = v_334.f_5.clone();
}
_ => {
__nm_trap();
}
}
}
x_336 = r_335;
t_337 = a2.f_5.clone();
{ let __nm_s = t_337;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_348 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_338 = __f0.clone();
t_339 = (((v_338) == (0u64)) as u8);
t_340 = (((x_336) < (v_338)) as u8);
t_341 = ((t_339) | (t_340));
if (t_341) != 0 {
t_342 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_343 = __nm_bofu(((v_338) as u128));
t_344 = __nm_bdec(t_343);
t_345 = __nm_cat(&*(Arc::<str>::from("the account holds no entry ")), &*(t_344));
t_346 = k_strata_kernel_ledger_refused_831dfb7b_u(x_329.clone(), t_342, Arc::<str>::from("ledger:bad-correction"), t_345);
r_347 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_346)) };
} else {
r_347 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
}
r_348 = r_347;
}
_ => {
__nm_trap();
}
}
}
x_349 = r_348;
{ let __nm_s = x_349;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_350 = __nm_bofs(((x_333) as i128));
t_351 = __nm_bofs(((x_7) as i128));
x_352 = __nm_badd(t_350, t_351);
t_353 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_354 = __nm_bofs(((t_353) as i128));
t_355 = __nm_blt(t_354, x_352.clone());
t_356 = Big::S(0i64);
t_357 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_358 = __nm_bofs(((t_357) as i128));
t_359 = __nm_bsub(t_356, t_358);
t_360 = __nm_blt(x_352.clone(), t_359);
t_361 = ((t_355) | (t_360));
if (t_361) != 0 {
t_362 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_363 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_364 = __nm_bofs(((t_363) as i128));
t_365 = __nm_bdec(t_364);
t_366 = __nm_cat(&*(Arc::<str>::from("the balance after the posting would be outside -")), &*(t_365));
t_367 = __nm_cat(&*(t_366), &*(Arc::<str>::from(" to ")));
t_368 = k_strata_kernel_limits_MAX_LEDGER_AMOUNT_25381db1(0u8);
t_369 = __nm_bofs(((t_368) as i128));
t_370 = __nm_bdec(t_369);
t_371 = __nm_cat(&*(t_367), &*(t_370));
t_372 = k_strata_kernel_ledger_refused_831dfb7b_u(x_329, t_362, Arc::<str>::from("ledger:invalid-amount"), t_371);
r_603 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(t_372)) };
} else {
if (((__nm_blt(x_352.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_352.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.post_in", &*(Arc::<str>::from("i64 out of range")));
} else {
}
x_373 = ((__nm_btos(x_352)) as i64);
t_374 = a2.f_0.clone();
t_375 = a2.f_1.clone();
t_376 = k_strata_kernel_ledger_scope_value_6b18bec3(x_5.clone());
t_377 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(t_374, t_375, t_376)) };
t_378 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_377);
{ let __nm_s = t_378;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_379 = __f0.clone();
t_380 = v_3.f_5.clone();
t_381 = a2.f_0.clone();
t_382 = a2.f_1.clone();
t_383 = k_strata_kernel_ledger_account_limit_3c970318_u(v_3.clone(), t_381, t_382, x_5.clone());
t_384 = a2.f_1.clone();
x_385 = k_strata_kernel_ledger_limits_of_63a1b83b_u(t_380, t_383, t_384);
t_386 = x_385.f_0.clone();
{ let __nm_s = t_386;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_412 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(x_329)) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_387 = __f0.clone();
t_388 = (((x_373) < (v_387)) as u8);
t_389 = (((x_333) < (v_387)) as u8);
t_390 = (((x_7) > ((0u64 as i64))) as u8);
t_391 = ((t_389) & (t_390));
t_392 = ((t_391) ^ (1u8));
t_393 = ((t_388) & (t_392));
if (t_393) != 0 {
t_394 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_395 = __nm_bofs(((x_373) as i128));
t_396 = __nm_bdec(t_395);
t_397 = __nm_cat(&*(Arc::<str>::from("the balance ")), &*(t_396));
t_398 = __nm_cat(&*(t_397), &*(Arc::<str>::from(" would be below the floor ")));
t_399 = __nm_bofs(((v_387) as i128));
t_400 = __nm_bdec(t_399);
t_401 = __nm_cat(&*(t_398), &*(t_400));
t_402 = k_strata_kernel_ledger_refused_831dfb7b_u(x_329, t_394, Arc::<str>::from("ledger:below-floor"), t_401);
r_411 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_402)) };
} else {
t_403 = __nm_bofs(((x_373) as i128));
t_404 = __nm_bdec(t_403);
t_405 = __nm_cat(&*(t_404), &*(Arc::<str>::from(" against floor ")));
t_406 = __nm_bofs(((v_387) as i128));
t_407 = __nm_bdec(t_406);
t_408 = __nm_cat(&*(t_405), &*(t_407));
t_409 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:floor"), t_408);
t_410 = { let mut __t = x_329; let __v = t_409; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
r_411 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_410)) };
}
r_412 = r_411;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_412;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_413 = __f0.clone();
t_414 = x_385.f_1.clone();
{ let __nm_s = t_414;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_440 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(v_413)) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_415 = __f0.clone();
t_416 = (((x_373) > (v_415)) as u8);
t_417 = (((x_333) > (v_415)) as u8);
t_418 = (((x_7) < ((0u64 as i64))) as u8);
t_419 = ((t_417) & (t_418));
t_420 = ((t_419) ^ (1u8));
t_421 = ((t_416) & (t_420));
if (t_421) != 0 {
t_422 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_423 = __nm_bofs(((x_373) as i128));
t_424 = __nm_bdec(t_423);
t_425 = __nm_cat(&*(Arc::<str>::from("the balance ")), &*(t_424));
t_426 = __nm_cat(&*(t_425), &*(Arc::<str>::from(" would be above the cap ")));
t_427 = __nm_bofs(((v_415) as i128));
t_428 = __nm_bdec(t_427);
t_429 = __nm_cat(&*(t_426), &*(t_428));
t_430 = k_strata_kernel_ledger_refused_831dfb7b_u(v_413, t_422, Arc::<str>::from("ledger:above-cap"), t_429);
r_439 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_430)) };
} else {
t_431 = __nm_bofs(((x_373) as i128));
t_432 = __nm_bdec(t_431);
t_433 = __nm_cat(&*(t_432), &*(Arc::<str>::from(" against cap ")));
t_434 = __nm_bofs(((v_415) as i128));
t_435 = __nm_bdec(t_434);
t_436 = __nm_cat(&*(t_433), &*(t_435));
t_437 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:cap"), t_436);
t_438 = { let mut __t = v_413; let __v = t_437; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
r_439 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_438)) };
}
r_440 = r_439;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_440;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_441 = __f0.clone();
t_442 = (((x_7) > ((0u64 as i64))) as u8);
t_443 = x_385.f_3.clone();
t_444 = a2.f_5.clone();
{ let __nm_s = t_444;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_446 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_445 = __f0.clone();
r_446 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_447 = ((t_443) & (r_446));
t_448 = ((t_447) ^ (1u8));
x_449 = ((t_442) & (t_448));
t_450 = x_385.f_2.clone();
{ let __nm_s = t_450;
match &*__nm_s.v {
__nm_Tstd_Option_f4e579db::C0 => {
r_495 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(v_441)) };
}
__nm_Tstd_Option_f4e579db::C1(__f0) => {
v_451 = __f0.clone();
if (x_449) != 0 {
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_455 = 0u64;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_452 = __f0.clone();
t_453 = v_451.f_1.clone();
t_454 = a4.f_3.clone();
r_455 = k_strata_kernel_ledger_credits_in_7f81ee2b_u(v_452, t_453, t_454);
}
_ => {
__nm_trap();
}
}
}
x_456 = r_455;
t_457 = __nm_bofu(((x_456) as u128));
t_458 = __nm_bofs(((x_7) as i128));
x_459 = __nm_badd(t_457, t_458);
t_460 = __nm_blit("18446744073709551615");
t_461 = __nm_blt(t_460, x_459.clone());
if (t_461) != 0 {
r_462 = __nm_blit("18446744073709551615");
} else {
r_462 = x_459;
}
if (((__nm_blt(r_462.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_462.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.post_in", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_463 = ((__nm_btos(r_462)) as u64);
t_464 = v_451.f_0.clone();
t_465 = (((t_464) < (x_463)) as u8);
if (t_465) != 0 {
t_466 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C11) };
t_467 = v_451.f_1.clone();
{ let __nm_s = t_467;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_468 = Arc::<str>::from("hour");
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_468 = Arc::<str>::from("day");
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_468 = Arc::<str>::from("week");
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_468 = Arc::<str>::from("month");
}
_ => {
__nm_trap();
}
}
}
t_469 = __nm_cat(&*(Arc::<str>::from("the credits of this ")), &*(r_468));
t_470 = __nm_cat(&*(t_469), &*(Arc::<str>::from(" would be ")));
t_471 = __nm_bofu(((x_463) as u128));
t_472 = __nm_bdec(t_471);
t_473 = __nm_cat(&*(t_470), &*(t_472));
t_474 = __nm_cat(&*(t_473), &*(Arc::<str>::from(", above the cap per period ")));
t_475 = v_451.f_0.clone();
t_476 = __nm_bofu(((t_475) as u128));
t_477 = __nm_bdec(t_476);
t_478 = __nm_cat(&*(t_474), &*(t_477));
t_479 = k_strata_kernel_ledger_refused_831dfb7b_u(v_441, t_466, Arc::<str>::from("ledger:above-period-cap"), t_478);
r_493 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_479)) };
} else {
t_480 = __nm_bofu(((x_463) as u128));
t_481 = __nm_bdec(t_480);
t_482 = __nm_cat(&*(t_481), &*(Arc::<str>::from(" credits this ")));
t_483 = v_451.f_1.clone();
{ let __nm_s = t_483;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerPeriod::C0 => {
r_484 = Arc::<str>::from("hour");
}
__nm_Tstrata_types_LedgerPeriod::C1 => {
r_484 = Arc::<str>::from("day");
}
__nm_Tstrata_types_LedgerPeriod::C2 => {
r_484 = Arc::<str>::from("week");
}
__nm_Tstrata_types_LedgerPeriod::C3 => {
r_484 = Arc::<str>::from("month");
}
_ => {
__nm_trap();
}
}
}
t_485 = __nm_cat(&*(t_482), &*(r_484));
t_486 = __nm_cat(&*(t_485), &*(Arc::<str>::from(" against ")));
t_487 = v_451.f_0.clone();
t_488 = __nm_bofu(((t_487) as u128));
t_489 = __nm_bdec(t_488);
t_490 = __nm_cat(&*(t_486), &*(t_489));
t_491 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:period-cap"), t_490);
t_492 = { let mut __t = v_441; let __v = t_491; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
r_493 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_492)) };
}
r_494 = r_493;
} else {
r_494 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(v_441)) };
}
r_495 = r_494;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_495;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_496 = __f0.clone();
t_497 = k_strata_kernel_ledger_PERIODS_00c6ec1a(0u8);
t_514 = { let __c0 = v_199.clone(); let __c1 = a4.f_3.clone(); let __c2 = x_449; let __c3 = x_7; (Arc::new(move |_a0: Tstrata_types_LedgerPeriod| -> Tstrata_types_LedgerPeriodTotal { k_strata_kernel_ledger_post_in_4e9ada9d_u_l_498(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal>) };
t_515 = Arc::new(Vec::<Tstrata_types_LedgerPeriodTotal>::new());
t_516 = 0u64;
t_517 = (t_497.len() as u64);
'l_L_518: loop {
__nm_tick("strata.kernel.ledger.post_in");
if ((((t_516) >= (t_517)) as u8)) != 0 {
break 'l_L_518;
} else {
}
{ let __v = (&*(t_514.clone()))(t_497[__nm_ix(t_516)].clone()); __nm_push("strata.kernel.ledger.post_in", &mut t_515, __v); }
t_516 = (t_516).wrapping_add(1u64);
}
x_519 = t_515;
t_520 = v_3.f_5.clone();
t_521 = a2.f_1.clone();
t_522 = k_strata_kernel_ledger_expiry_expiry_of_37085838_u(t_520, t_521);
{ let __nm_s = t_522;
match &*__nm_s.v {
__nm_Tstd_Option_28ed1865::C0 => {
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_524 = Tstd_Option_3b775134 { v: Arc::new(__nm_Tstd_Option_3b775134::C0) };
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_523 = __f0.clone();
r_524 = v_523.f_8.clone();
}
_ => {
__nm_trap();
}
}
}
r_533 = r_524;
}
__nm_Tstd_Option_28ed1865::C1(__f0) => {
v_525 = __f0.clone();
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_530 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_526 = __f0.clone();
t_527 = v_526.f_8.clone();
{ let __nm_s = t_527;
match &*__nm_s.v {
__nm_Tstd_Option_3b775134::C0 => {
r_529 = Arc::new(Vec::<Tstrata_types_LedgerBucket>::new());
}
__nm_Tstd_Option_3b775134::C1(__f0) => {
v_528 = __f0.clone();
r_529 = v_528;
}
_ => {
__nm_trap();
}
}
}
r_530 = r_529;
}
_ => {
__nm_trap();
}
}
}
t_531 = a4.f_3.clone();
t_532 = k_strata_kernel_ledger_expiry_apply_entry_6c429075_u(r_530, x_333, x_7, t_531, v_525);
r_533 = k_strata_kernel_ledger_expiry_header_bucke_48b95898(t_532);
}
_ => {
__nm_trap();
}
}
}
x_534 = r_533;
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
t_535 = a2.f_0.clone();
r_537 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_535)) };
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_536 = __f0.clone();
r_537 = v_536.f_1.clone();
}
_ => {
__nm_trap();
}
}
}
x_538 = r_537;
{ let __nm_s = v_199.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_540 = a4.f_3.clone();
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_539 = __f0.clone();
r_540 = v_539.f_6.clone();
}
_ => {
__nm_trap();
}
}
}
x_541 = r_540;
x_542 = (x_336).wrapping_add(1u64);
x_543 = k_strata_kernel_ledger_chain_previous_of_a6667eca_u(v_199, x_156.clone());
t_544 = a2.f_2.clone();
t_545 = a2.f_3.clone();
t_546 = a2.f_4.clone();
t_547 = a4.f_1.clone();
{ let __nm_s = t_547;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_549 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_549 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_548 = __f0.clone();
r_549 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_548)) };
}
_ => {
__nm_trap();
}
}
}
t_550 = a4.f_3.clone();
t_551 = a2.f_5.clone();
t_552 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_553 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_554 = Tstrata_types_LedgerEntry { f_0: x_156.clone(), f_1: x_542, f_2: t_544, f_3: t_545, f_4: t_546, f_5: r_549, f_6: t_550, f_7: t_551, f_8: a3, f_9: t_552, f_10: t_553 };
x_555 = k_strata_kernel_ledger_chain_seal_d53f28e4_u(t_554, x_543);
x_556 = x_555.f_10.clone();
x_557 = x_555.f_1.clone();
t_558 = a2.f_1.clone();
t_559 = k_strata_kernel_ledger_scope_value_6b18bec3(x_5.clone());
t_560 = Tstrata_types_LedgerAmount { f_0: x_373 };
x_561 = Tstrata_types_LedgerAccount { f_0: x_156.clone(), f_1: x_538, f_2: t_558, f_3: t_559, f_4: t_560, f_5: x_542, f_6: x_541, f_7: x_519, f_8: x_534, f_9: x_556 };
t_562 = a2.f_0.clone();
t_563 = a2.f_1.clone();
t_564 = k_strata_kernel_ledger_scope_value_6b18bec3(x_5);
t_565 = a2.f_2.clone();
t_566 = Tstrata_types_LedgerAmount { f_0: x_373 };
t_567 = Tstrata_types_LedgerAmount { f_0: x_333 };
t_568 = a2.f_4.clone();
x_569 = Tstrata_types_EventBody { v: Arc::new(__nm_Tstrata_types_EventBody::C8(x_156, t_562, t_563, t_564, t_565, t_566, t_567, x_557, t_568)) };
t_570 = __nm_bofu(((x_557) as u128));
t_571 = __nm_bdec(t_570);
t_572 = __nm_cat(&*(Arc::<str>::from("entry ")), &*(t_571));
t_573 = __nm_cat(&*(t_572), &*(Arc::<str>::from(" of the account, balance ")));
t_574 = __nm_bofs(((x_333) as i128));
t_575 = __nm_bdec(t_574);
t_576 = __nm_cat(&*(t_573), &*(t_575));
t_577 = __nm_cat(&*(t_576), &*(Arc::<str>::from(" to ")));
t_578 = __nm_bofs(((x_373) as i128));
t_579 = __nm_bdec(t_578);
t_580 = __nm_cat(&*(t_577), &*(t_579));
t_581 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("ledger:posted"), t_580);
x_582 = { let mut __t = v_496; let __v = t_581; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_583 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_584 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C0(x_561.clone())) };
t_585 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_584)) };
t_586 = { let mut __t = t_583; let __v = t_585; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_587 = Tstrata_types_LedgerDelta { v: Arc::new(__nm_Tstrata_types_LedgerDelta::C1(x_555.clone())) };
t_588 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C8(t_587)) };
t_589 = { let mut __t = t_586; let __v = t_588; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_590 = Arc::new(Vec::<Tstrata_types_EventBody>::new());
t_591 = { let mut __t = t_590; let __v = x_569; __nm_push("strata.kernel.ledger.post_in", &mut __t, __v); __t };
t_592 = k_strata_kernel_ledger_balance_of_39f03729(x_561);
t_593 = Tstrata_types_LedgerPostingResult { f_0: x_555, f_1: t_592, f_2: 0u8 };
t_594 = Tstrata_kernel_ledger_Posted { f_0: t_589, f_1: t_591, f_2: t_593, f_3: x_582 };
r_596 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(t_594)) };
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_595 = __f0.clone();
r_596 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_595)) };
}
_ => {
__nm_trap();
}
}
}
r_598 = r_596;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_597 = __f0.clone();
r_598 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_597)) };
}
_ => {
__nm_trap();
}
}
}
r_600 = r_598;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_599 = __f0.clone();
r_600 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_599)) };
}
_ => {
__nm_trap();
}
}
}
r_602 = r_600;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_601 = __f0.clone();
r_602 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_601)) };
}
_ => {
__nm_trap();
}
}
}
r_603 = r_602;
}
r_605 = r_603;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_604 = __f0.clone();
r_605 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_604)) };
}
_ => {
__nm_trap();
}
}
}
r_607 = r_605;
}
__nm_Tstd_Option_3b8476c3::C1(__f0) => {
v_606 = __f0.clone();
r_607 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C0(v_606)) };
}
_ => {
__nm_trap();
}
}
}
r_609 = r_607;
}
__nm_Tstrata_types_Result_edcafb61::C1(__f0) => {
v_608 = __f0.clone();
r_609 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_608)) };
}
_ => {
__nm_trap();
}
}
}
r_611 = r_609;
}
__nm_Tstrata_types_Result_480696e4::C1(__f0) => {
v_610 = __f0.clone();
r_611 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_610)) };
}
_ => {
__nm_trap();
}
}
}
r_612 = r_611;
}
r_613 = r_612;
}
r_614 = r_613;
}
r_615 = r_614;
}
r_616 = r_615;
}
r_618 = r_616;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_617 = __f0.clone();
r_618 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_617)) };
}
_ => {
__nm_trap();
}
}
}
r_620 = r_618;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_619 = __f0.clone();
r_620 = Tstrata_types_Result_e2eba7b7 { v: Arc::new(__nm_Tstrata_types_Result_e2eba7b7::C1(v_619)) };
}
_ => {
__nm_trap();
}
}
}
r_621 = r_620;
}
r_622 = r_621;
}
_ => {
__nm_trap();
}
}
}
return r_622;
}

pub fn k_strata_kernel_ledger_post_in_4e9ada9d_u_l_498(mut cp_499: Tstd_Option_ddb9eb7d, mut cp_501: Tstrata_types_Timestamp, mut cp_505: u8, mut cp_507: i64, mut a0: Tstrata_types_LedgerPeriod) -> Tstrata_types_LedgerPeriodTotal {
let mut v_500: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut r_502: u64 = 0u64;
let mut x_503: u64 = 0u64;
let mut t_504: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_506: Big = Big::default();
let mut t_508: Big = Big::default();
let mut x_509: Big = Big::default();
let mut t_510: Big = Big::default();
let mut t_511: u8 = 0u8;
let mut r_512: Big = Big::default();
let mut r_513: u64 = 0u64;
{ let __nm_s = cp_499;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
r_502 = 0u64;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_500 = __f0.clone();
r_502 = k_strata_kernel_ledger_credits_in_7f81ee2b_u(v_500, a0.clone(), cp_501.clone());
}
_ => {
__nm_trap();
}
}
}
x_503 = r_502;
t_504 = k_strata_kernel_ledger_period_start_7e1c52fb_u(a0.clone(), cp_501);
if (cp_505) != 0 {
t_506 = __nm_bofu(((x_503) as u128));
t_508 = __nm_bofs(((cp_507) as i128));
x_509 = __nm_badd(t_506, t_508);
t_510 = __nm_blit("18446744073709551615");
t_511 = __nm_blt(t_510, x_509.clone());
if (t_511) != 0 {
r_512 = __nm_blit("18446744073709551615");
} else {
r_512 = x_509;
}
if (((__nm_blt(r_512.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_512.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.post_in", &*(Arc::<str>::from("u64 out of range")));
} else {
}
r_513 = ((__nm_btos(r_512)) as u64);
} else {
r_513 = x_503;
}
return Tstrata_types_LedgerPeriodTotal { f_0: a0, f_1: t_504, f_2: r_513 };
}

pub fn k_strata_kernel_ledger_posting_needs_ea575041_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_LedgerPostingRequest) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_3: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut x_4: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_7: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_11: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_14: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_15: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_16: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_17: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
t_0 = a1.f_6.clone();
x_1 = k_strata_kernel_ledger_scope_text_dc8db58d(t_0);
t_2 = a1.f_0.clone();
t_3 = a1.f_1.clone();
x_4 = k_strata_kernel_ledger_account_id_baae09fe_u(a0, t_2, t_3, x_1.clone());
t_5 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_6 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_4.clone())) };
t_7 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_6)) };
t_8 = { let mut __t = t_5; let __v = t_7; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
t_9 = a1.f_3.clone();
t_10 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C1(x_4, t_9)) };
t_11 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_10)) };
t_12 = { let mut __t = t_8; let __v = t_11; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
t_13 = a1.f_0.clone();
t_14 = a1.f_1.clone();
t_15 = k_strata_kernel_ledger_scope_value_6b18bec3(x_1);
t_16 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(t_13, t_14, t_15)) };
t_17 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_16)) };
return { let mut __t = t_12; let __v = t_17; __nm_push("strata.kernel.ledger.posting_needs", &mut __t, __v); __t };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3(mut a0: Tstrata_types_LedgerOrder) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { k_strata_kernel_ledger_rank_order_8a7075c3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>) };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_l_0(mut cp_17: Tstrata_types_LedgerOrder, mut a0: Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> {
return { let __c0 = cp_17; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> Tstd_Ordering { k_strata_kernel_ledger_rank_order_8a7075c3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_l_1(mut cp_2: Tstrata_types_LedgerOrder, mut cp_4: Tstrata_types_LedgerAccount, mut a0: Tstrata_types_LedgerAccount) -> Tstd_Ordering {
let mut t_3: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_5: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_6: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_7: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_11: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_13: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_14: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOrder::C0 => {
t_3 = a0.f_4.clone();
t_5 = cp_4.f_4.clone();
r_8 = k_strata_types_LedgerAmount_cmp_526942f9_u(t_3, t_5);
}
__nm_Tstrata_types_LedgerOrder::C1 => {
t_6 = cp_4.f_4.clone();
t_7 = a0.f_4.clone();
r_8 = k_strata_types_LedgerAmount_cmp_526942f9_u(t_6, t_7);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_8;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_9 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { k_strata_types_LedgerOwner_cmp_5f87f7d8(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>) };
t_10 = cp_4.f_1.clone();
t_11 = a0.f_1.clone();
t_12 = k_std_Option_cmp_cacbf1ff_u(t_9, t_10, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_13 = cp_4.f_0.clone();
t_14 = a0.f_0.clone();
r_15 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(t_13, t_14);
}
__nm_Tstd_Ordering::C2 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
__nm_Tstd_Ordering::C2 => {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_kernel_ledger_rank_order_8a7075c3_u(mut a0: Tstrata_types_LedgerOrder, mut a1: Tstrata_types_LedgerAccount, mut a2: Tstrata_types_LedgerAccount) -> Tstd_Ordering {
let mut t_0: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_1: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_2: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_3: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut r_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>);
let mut t_6: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_7: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_8: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_9: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_10: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut r_11: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_12: Tstd_Ordering = Tstd_Ordering::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerOrder::C0 => {
t_0 = a2.f_4.clone();
t_1 = a1.f_4.clone();
r_4 = k_strata_types_LedgerAmount_cmp_526942f9_u(t_0, t_1);
}
__nm_Tstrata_types_LedgerOrder::C1 => {
t_2 = a1.f_4.clone();
t_3 = a2.f_4.clone();
r_4 = k_strata_types_LedgerAmount_cmp_526942f9_u(t_2, t_3);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_5 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering> { k_strata_types_LedgerOwner_cmp_5f87f7d8(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Tstd_Ordering>>) };
t_6 = a1.f_1.clone();
t_7 = a2.f_1.clone();
t_8 = k_std_Option_cmp_cacbf1ff_u(t_5, t_6, t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_9 = a1.f_0.clone();
t_10 = a2.f_0.clone();
r_11 = k_strata_types_LedgerAccountId_cmp_fdb30c32_u(t_9, t_10);
}
__nm_Tstd_Ordering::C2 => {
r_11 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
__nm_Tstd_Ordering::C2 => {
r_12 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_ledger_rank_row_d99bd86d(mut a0: Tstrata_types_LedgerAccount) -> Tstd_Option_775b794a {
let mut t_0: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_1: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_2: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_3: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: Tstrata_types_LedgerAccountRank = Tstrata_types_LedgerAccountRank::__nm_zero();
let mut r_6: Tstd_Option_775b794a = Tstd_Option_775b794a::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_6 = Tstd_Option_775b794a { v: Arc::new(__nm_Tstd_Option_775b794a::C0) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a0.f_3.clone();
t_3 = a0.f_4.clone();
t_4 = a0.f_5.clone();
t_5 = Tstrata_types_LedgerAccountRank { f_0: v_1, f_1: t_2, f_2: t_3, f_3: t_4 };
r_6 = Tstd_Option_775b794a { v: Arc::new(__nm_Tstd_Option_775b794a::C1(t_5)) };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5(mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_0(mut cp_41: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>> {
return { let __c0 = cp_41; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOrder| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_1(mut cp_39: Tstrata_types_LedgerUnit, mut cp_40: Arc<str>, mut a0: Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>> {
return { let __c0 = cp_39; let __c1 = cp_40; let __c2 = a0; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_2(mut cp_36: Tstrata_types_LedgerUnit, mut cp_37: Arc<str>, mut cp_38: Tstrata_types_LedgerOrder, mut a0: u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa> {
return { let __c0 = a0; let __c1 = cp_36; let __c2 = cp_37; let __c3 = cp_38; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Tstrata_types_Result_2444e8aa { k_strata_kernel_ledger_ranked_needs_6097b1c5_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa>) };
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_l_3(mut cp_8: u32, mut cp_25: Tstrata_types_LedgerUnit, mut cp_26: Arc<str>, mut cp_28: Tstrata_types_LedgerOrder, mut a0: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_4: u32 = 0u32;
let mut t_5: u32 = 0u32;
let mut t_6: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_7: u32 = 0u32;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: u32 = 0u32;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: u32 = 0u32;
let mut t_20: Big = Big::default();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_29: u32 = 0u32;
let mut t_30: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_31: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_33: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
let mut v_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_35: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
t_4 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_5 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_6 = k_strata_kernel_ledger_page_d6bef7f7_u(a0, t_4, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_7 = __f0.clone();
t_9 = __nm_bofu(((cp_8) as u128));
t_10 = __nm_bofu(((v_7) as u128));
x_11 = __nm_badd(t_9, t_10);
t_12 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_13 = __nm_bofu(((t_12) as u128));
t_14 = __nm_blt(t_13, x_11.clone());
if (t_14) != 0 {
t_15 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_16 = __nm_bdec(x_11);
t_17 = __nm_cat(&*(Arc::<str>::from("scan-bound-exceeded: the listing would examine ")), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(" accounts, more than ")));
t_19 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_20 = __nm_bofu(((t_19) as u128));
t_21 = __nm_bdec(t_20);
t_22 = __nm_cat(&*(t_18), &*(t_21));
t_23 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_15, Arc::<str>::from("ledger:scan-bound-exceeded"), t_22);
r_33 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(t_23)) };
} else {
t_24 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_27 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_26);
t_29 = (v_7).wrapping_add(1u32);
t_30 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(cp_25, t_27, cp_28, cp_8, t_29)) };
t_31 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_30)) };
t_32 = { let mut __t = t_24; let __v = t_31; __nm_push("strata.kernel.ledger.ranked_needs", &mut __t, __v); __t };
r_33 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_32)) };
}
r_35 = r_33;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_34 = __f0.clone();
r_35 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

pub fn k_strata_kernel_ledger_ranked_needs_6097b1c5_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Arc<str>, mut a2: Tstrata_types_LedgerOrder, mut a3: u32, mut a4: Tstd_Option_e029f5cd) -> Tstrata_types_Result_2444e8aa {
let mut t_0: u32 = 0u32;
let mut t_1: u32 = 0u32;
let mut t_2: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_3: u32 = 0u32;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut x_6: Big = Big::default();
let mut t_7: u32 = 0u32;
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: u32 = 0u32;
let mut t_15: Big = Big::default();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_21: u32 = 0u32;
let mut t_22: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_23: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_25: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
let mut v_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_27: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
t_0 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_1 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_2 = k_strata_kernel_ledger_page_d6bef7f7_u(a4, t_0, t_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_3 = __f0.clone();
t_4 = __nm_bofu(((a3) as u128));
t_5 = __nm_bofu(((v_3) as u128));
x_6 = __nm_badd(t_4, t_5);
t_7 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_8 = __nm_bofu(((t_7) as u128));
t_9 = __nm_blt(t_8, x_6.clone());
if (t_9) != 0 {
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_11 = __nm_bdec(x_6);
t_12 = __nm_cat(&*(Arc::<str>::from("scan-bound-exceeded: the listing would examine ")), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" accounts, more than ")));
t_14 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
t_15 = __nm_bofu(((t_14) as u128));
t_16 = __nm_bdec(t_15);
t_17 = __nm_cat(&*(t_13), &*(t_16));
t_18 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_10, Arc::<str>::from("ledger:scan-bound-exceeded"), t_17);
r_25 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(t_18)) };
} else {
t_19 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_20 = k_strata_kernel_ledger_scope_value_6b18bec3(a1);
t_21 = (v_3).wrapping_add(1u32);
t_22 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(a0, t_20, a2, a3, t_21)) };
t_23 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_22)) };
t_24 = { let mut __t = t_19; let __v = t_23; __nm_push("strata.kernel.ledger.ranked_needs", &mut __t, __v); __t };
r_25 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C0(t_24)) };
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_26 = __f0.clone();
r_27 = Tstrata_types_Result_2444e8aa { v: Arc::new(__nm_Tstrata_types_Result_2444e8aa::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_ledger_read_balance_ba483680(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> { k_strata_kernel_ledger_read_balance_ba483680_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_0(mut cp_63: Tstrata_types_State, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> {
return { let __c0 = cp_63; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> { k_strata_kernel_ledger_read_balance_ba483680_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_1(mut cp_61: Tstrata_types_State, mut cp_62: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> {
return { let __c0 = cp_61; let __c1 = cp_62; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> { k_strata_kernel_ledger_read_balance_ba483680_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_2(mut cp_58: Tstrata_types_State, mut cp_59: Tstrata_types_LedgerOwner, mut cp_60: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> {
return { let __c0 = cp_58; let __c1 = cp_59; let __c2 = cp_60; let __c3 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> { k_strata_kernel_ledger_read_balance_ba483680_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_3(mut cp_54: Tstrata_types_State, mut cp_55: Tstrata_types_LedgerOwner, mut cp_56: Tstrata_types_LedgerUnit, mut cp_57: Arc<str>, mut a0: u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> {
return { let __c0 = cp_54; let __c1 = cp_55; let __c2 = cp_56; let __c3 = cp_57; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_18778fd6 { k_strata_kernel_ledger_read_balance_ba483680_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>) };
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_l_4(mut cp_5: Tstrata_types_State, mut cp_9: Tstrata_types_LedgerOwner, mut cp_14: Tstrata_types_LedgerUnit, mut cp_23: Arc<str>, mut cp_34: u8, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut t_6: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_7: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_11: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_12: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_18: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_21: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_22: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_28: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_29: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_30: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_31: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_32: u8 = 0u8;
let mut t_33: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_35: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_39: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_40: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_43: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_44: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_45: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_48: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_49: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_50: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_51: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_52: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_53: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
t_6 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_5.clone(), a0.clone());
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_7 = __f0.clone();
t_8 = a0.f_1.clone();
t_10 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_9.clone())) };
t_11 = k_strata_kernel_ledger_may_read_98ad4855_u(v_7.clone(), t_8, t_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_12 = __f0.clone();
t_13 = v_7.f_5.clone();
t_15 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_13, cp_14.clone());
t_16 = ((t_15) ^ (1u8));
if (t_16) != 0 {
t_17 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(cp_14);
r_49 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_17)) };
} else {
t_18 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_19 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_12, t_18);
t_20 = a0.f_1.clone();
t_21 = a0.f_3.clone();
t_22 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_9.clone())) };
t_24 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(v_7.clone(), t_20, t_21, t_22, cp_14.clone(), cp_23.clone());
t_25 = ((t_24) ^ (1u8));
t_26 = ((t_19) & (t_25));
if (t_26) != 0 {
t_27 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_48 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_27)) };
} else {
t_28 = v_7.f_0.clone();
x_29 = k_strata_kernel_ledger_account_id_baae09fe_u(t_28, cp_9, cp_14.clone(), cp_23.clone());
t_30 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_29.clone())) };
t_31 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_5, t_30);
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_32 = __f0.clone();
t_33 = k_strata_kernel_ledger_header_1054e0dd_u(v_7, x_29.clone());
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (cp_34) != 0 {
t_35 = Tstrata_types_LedgerAmount { f_0: (0u64 as i64) };
t_36 = __nm_seq(&*(cp_23.clone()), &*(Arc::<str>::from("")));
t_37 = ((t_36) ^ (1u8));
if (t_37) != 0 {
t_38 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_23);
r_39 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_38)) };
} else {
r_39 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}
t_40 = Tstrata_types_LedgerBalance { f_0: x_29, f_1: cp_14, f_2: t_35, f_3: 0u64, f_4: r_39 };
r_42 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_40)) };
} else {
t_41 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_42 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_41)) };
}
r_45 = r_42;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_43 = __f0.clone();
t_44 = k_strata_kernel_ledger_balance_of_39f03729(v_43);
r_45 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_47;
}
r_49 = r_48;
}
r_51 = r_49;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_50 = __f0.clone();
r_51 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_50)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_51;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_52 = __f0.clone();
r_53 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
return r_53;
}

pub fn k_strata_kernel_ledger_read_balance_ba483680_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>, mut a4: u8, mut a5: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_13: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_14: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_20: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_21: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_23: u8 = 0u8;
let mut t_24: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_25: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_29: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_30: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_33: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_34: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_35: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_36: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_37: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_38: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_39: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a5.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a5.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a1.clone())) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
t_6 = v_1.f_5.clone();
t_7 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_6, a2.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(a2);
r_39 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_9)) };
} else {
t_10 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_11 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_5, t_10);
t_12 = a5.f_1.clone();
t_13 = a5.f_3.clone();
t_14 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a1.clone())) };
t_15 = k_strata_kernel_ledger_policy_account_perm_667cf088_u(v_1.clone(), t_12, t_13, t_14, a2.clone(), a3.clone());
t_16 = ((t_15) ^ (1u8));
t_17 = ((t_11) & (t_16));
if (t_17) != 0 {
t_18 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_38 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_18)) };
} else {
t_19 = v_1.f_0.clone();
x_20 = k_strata_kernel_ledger_account_id_baae09fe_u(t_19, a1, a2.clone(), a3.clone());
t_21 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_20.clone())) };
t_22 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_21);
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_ledger_header_1054e0dd_u(v_1, x_20.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (a4) != 0 {
t_25 = Tstrata_types_LedgerAmount { f_0: (0u64 as i64) };
t_26 = __nm_seq(&*(a3.clone()), &*(Arc::<str>::from("")));
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
t_28 = k_strata_kernel_ledger_scope_value_6b18bec3(a3);
r_29 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_28)) };
} else {
r_29 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}
t_30 = Tstrata_types_LedgerBalance { f_0: x_20, f_1: a2, f_2: t_25, f_3: 0u64, f_4: r_29 };
r_32 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_30)) };
} else {
t_31 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_32 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_31)) };
}
r_35 = r_32;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_33 = __f0.clone();
t_34 = k_strata_kernel_ledger_balance_of_39f03729(v_33);
r_35 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_34)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_35;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_36 = __f0.clone();
r_37 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_36)) };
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
r_41 = r_39;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_41;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_42 = __f0.clone();
r_43 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_42)) };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_e5b655bd { k_strata_kernel_ledger_read_definitions_5894fe42_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd>) };
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd {
let mut t_2: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_6: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_7: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_12: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_13: u8 = 0u8;
let mut t_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_15: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_16: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_18: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_19: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_20: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>);
let mut t_21: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_23: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_24: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_25: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_26: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_27: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_29: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_LedgerDefinitions = Tstrata_types_LedgerDefinitions::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_42: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
t_2 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_1.clone(), a0.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_3 = __f0.clone();
t_4 = a0.f_1.clone();
t_5 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_6 = k_strata_kernel_ledger_may_read_98ad4855_u(v_3.clone(), t_4, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_7 = __f0.clone();
t_8 = a0.f_1.clone();
t_9 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_10 = k_strata_kernel_ledger_holds_d112e576_u(v_3.clone(), t_8, t_9);
if (t_10) != 0 {
t_11 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
t_12 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_1, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_13 = __f0.clone();
t_14 = v_3.f_5.clone();
x_15 = k_strata_kernel_ledger_declarations_91c22ab5(t_14);
t_16 = x_15.f_0.clone();
x_17 = k_std_map_keys_6ebba5e6(t_16);
t_18 = x_15.f_1.clone();
x_19 = k_std_map_keys_24c7161e(t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { k_strata_types_LedgerLimit_cmp_9a85570c(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>) };
t_21 = x_15.f_2.clone();
t_22 = v_3.f_9.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_27 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_23 = __f0.clone();
t_24 = v_23.f_2.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_26 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_25 = __f0.clone();
r_26 = v_25;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
t_28 = k_std_array_concat_006338b0_u(t_21, r_27);
x_29 = k_std_array_sort_3cd471a2_u(t_20, t_28);
t_30 = Tstrata_types_LedgerDefinitions { f_0: x_17, f_1: x_19, f_2: x_29 };
r_32 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C0(t_30)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_32;
} else {
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_34 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_35 = __nm_cat(&*(Arc::<str>::from("a read of the definitions needs ")), &*(t_34));
t_36 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_37 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_38 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(t_37));
t_39 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_40 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(t_39));
t_41 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_38, t_40);
t_42 = { let mut __t = t_36; let __v = t_41; __nm_push("strata.kernel.ledger.read_definitions", &mut __t, __v); __t };
t_43 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_44 = Tstrata_types_DomainError { f_0: t_33, f_1: t_35, f_2: t_42, f_3: t_43 };
r_45 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(t_44)) };
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_48 = __f0.clone();
r_49 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_48)) };
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

pub fn k_strata_kernel_ledger_read_definitions_5894fe42_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_e5b655bd {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_10: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_13: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_14: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut x_15: Arc<Vec<Tstrata_types_LedgerUnit>> = Arc::new(Vec::new());
let mut t_16: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut x_17: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_18: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>);
let mut t_19: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_21: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_22: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_24: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_25: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut x_27: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_LedgerDefinitions = Tstrata_types_LedgerDefinitions::__nm_zero();
let mut v_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_30: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut t_31: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_41: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_43: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_e5b655bd = Tstrata_types_Result_e5b655bd::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a1.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
t_6 = a1.f_1.clone();
t_7 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_8 = k_strata_kernel_ledger_holds_d112e576_u(v_1.clone(), t_6, t_7);
if (t_8) != 0 {
t_9 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
t_10 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_11 = __f0.clone();
t_12 = v_1.f_5.clone();
x_13 = k_strata_kernel_ledger_declarations_91c22ab5(t_12);
t_14 = x_13.f_0.clone();
x_15 = k_std_map_keys_6ebba5e6(t_14);
t_16 = x_13.f_1.clone();
x_17 = k_std_map_keys_24c7161e(t_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering> { k_strata_types_LedgerLimit_cmp_9a85570c(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Tstd_Ordering>>) };
t_19 = x_13.f_2.clone();
t_20 = v_1.f_9.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_25 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_21 = __f0.clone();
t_22 = v_21.f_2.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_24 = Arc::new(Vec::<Tstrata_types_LedgerLimit>::new());
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_23 = __f0.clone();
r_24 = v_23;
}
_ => {
__nm_trap();
}
}
}
r_25 = r_24;
}
_ => {
__nm_trap();
}
}
}
t_26 = k_std_array_concat_006338b0_u(t_19, r_25);
x_27 = k_std_array_sort_3cd471a2_u(t_18, t_26);
t_28 = Tstrata_types_LedgerDefinitions { f_0: x_15, f_1: x_17, f_2: x_27 };
r_30 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C0(t_28)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_29 = __f0.clone();
r_30 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_30;
} else {
t_31 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_32 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_33 = __nm_cat(&*(Arc::<str>::from("a read of the definitions needs ")), &*(t_32));
t_34 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_35 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_36 = __nm_cat(&*(Arc::<str>::from("permission:capability:")), &*(t_35));
t_37 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_38 = __nm_cat(&*(Arc::<str>::from("does not hold ")), &*(t_37));
t_39 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_36, t_38);
t_40 = { let mut __t = t_34; let __v = t_39; __nm_push("strata.kernel.ledger.read_definitions", &mut __t, __v); __t };
t_41 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_42 = Tstrata_types_DomainError { f_0: t_31, f_1: t_33, f_2: t_40, f_3: t_41 };
r_43 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(t_42)) };
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_e5b655bd { v: Arc::new(__nm_Tstrata_types_Result_e5b655bd::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_0(mut cp_135: Tstrata_types_State, mut a0: Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>> {
return { let __c0 = cp_135; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_1(mut cp_133: Tstrata_types_State, mut cp_134: Tstrata_types_LedgerOwner, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>> {
return { let __c0 = cp_133; let __c1 = cp_134; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_2(mut cp_130: Tstrata_types_State, mut cp_131: Tstrata_types_LedgerOwner, mut cp_132: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>> {
return { let __c0 = cp_130; let __c1 = cp_131; let __c2 = cp_132; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_dc91a3d8| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_3(mut cp_126: Tstrata_types_State, mut cp_127: Tstrata_types_LedgerOwner, mut cp_128: Tstrata_types_LedgerUnit, mut cp_129: Arc<str>, mut a0: Tstd_Option_dc91a3d8) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>> {
return { let __c0 = cp_126; let __c1 = cp_127; let __c2 = cp_128; let __c3 = cp_129; let __c4 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>> { k_strata_kernel_ledger_read_entries_5ca58da7_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_4(mut cp_121: Tstrata_types_State, mut cp_122: Tstrata_types_LedgerOwner, mut cp_123: Tstrata_types_LedgerUnit, mut cp_124: Arc<str>, mut cp_125: Tstd_Option_dc91a3d8, mut a0: Tstd_Option_e029f5cd) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>> {
return { let __c0 = cp_121; let __c1 = cp_122; let __c2 = cp_123; let __c3 = a0; let __c4 = cp_124; let __c5 = cp_125; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492> { k_strata_kernel_ledger_read_entries_5ca58da7_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_44(mut cp_45: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut r_48: u8 = 0u8;
{ let __nm_s = cp_45;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_48 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_46 = __f0.clone();
t_47 = a0.f_1.clone();
r_48 = (((v_46) < (t_47)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_5(mut cp_115: Tstrata_types_State, mut cp_116: Tstrata_types_LedgerOwner, mut cp_117: Tstrata_types_LedgerUnit, mut cp_118: Tstd_Option_e029f5cd, mut cp_119: Arc<str>, mut cp_120: Tstd_Option_dc91a3d8, mut a0: u8) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492> {
return { let __c0 = cp_115; let __c1 = cp_116; let __c2 = cp_117; let __c3 = cp_118; let __c4 = cp_119; let __c5 = a0; let __c6 = cp_120; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_306a0492 { k_strata_kernel_ledger_read_entries_5ca58da7_l_6(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_306a0492>) };
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_6(mut cp_7: Tstrata_types_State, mut cp_11: Tstrata_types_LedgerOwner, mut cp_16: Tstrata_types_LedgerUnit, mut cp_20: Tstd_Option_e029f5cd, mut cp_26: Arc<str>, mut cp_33: u8, mut cp_40: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_306a0492 {
let mut t_8: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_10: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_12: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_13: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_14: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_21: u32 = 0u32;
let mut t_22: u32 = 0u32;
let mut t_23: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_24: u32 = 0u32;
let mut t_25: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_27: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_28: u32 = 0u32;
let mut t_29: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_30: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_31: u8 = 0u8;
let mut t_32: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_35: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_36: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
let mut t_37: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_38: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_39: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_41: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_42: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_43: u8 = 0u8;
let mut t_49: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_50: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_51: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut x_59: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u8 = 0u8;
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut r_66: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_67: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut t_70: u8 = 0u8;
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_76: u64 = 0u64;
let mut r_77: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_78: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_79: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_80: u8 = 0u8;
let mut t_88: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut r_89: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_90: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_91: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_92: u8 = 0u8;
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut t_95: u8 = 0u8;
let mut v_96: u64 = 0u64;
let mut r_97: u8 = 0u8;
let mut t_98: u8 = 0u8;
let mut t_99: u8 = 0u8;
let mut t_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_101: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
let mut r_102: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_103: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_104: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_105: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_106: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_107: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_108: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_109: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_110: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_111: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_112: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_113: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_114: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
t_8 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_7.clone(), a0.clone());
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_9 = __f0.clone();
t_10 = a0.f_1.clone();
t_12 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(cp_11.clone())) };
t_13 = k_strata_kernel_ledger_may_read_98ad4855_u(v_9.clone(), t_10, t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_14 = __f0.clone();
t_15 = v_9.f_5.clone();
t_17 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_15, cp_16.clone());
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
t_19 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(cp_16);
r_110 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_19)) };
} else {
t_21 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_22 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_23 = k_strata_kernel_ledger_page_d6bef7f7_u(cp_20, t_21, t_22);
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_24 = __f0.clone();
t_25 = v_9.f_0.clone();
x_27 = k_strata_kernel_ledger_account_id_baae09fe_u(t_25, cp_11.clone(), cp_16.clone(), cp_26.clone());
x_28 = (v_24).wrapping_add(1u32);
t_29 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_27.clone())) };
t_30 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_7.clone(), t_29);
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_31 = __f0.clone();
t_32 = k_strata_kernel_ledger_header_1054e0dd_u(v_9.clone(), x_27.clone());
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (cp_33) != 0 {
t_34 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_35 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_36 = Tstd_Tuple2_12ff1483 { f_0: t_34, f_1: t_35 };
r_38 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_36)) };
} else {
t_37 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_38 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_37)) };
}
r_105 = r_38;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_39 = __f0.clone();
t_41 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_27.clone(), cp_40.clone(), x_28)) };
t_42 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_7, t_41);
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_43 = __f0.clone();
t_49 = { let __c0 = cp_40.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_l_44(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_50 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_9.clone(), x_27);
x_51 = k_std_array_filter_b5f35768_u(t_49, t_50);
t_52 = Big::S(0i64);
t_53 = __nm_bofu((((x_51.len() as u64)) as u128));
t_54 = __nm_bofu(((v_24) as u128));
t_55 = Big::S(1i64);
t_56 = __nm_badd(t_54, t_55);
t_57 = k_std_int_min_dc475d91_u(t_53, t_56);
t_58 = __nm_bofu((((x_51.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), t_52.clone())) | (__nm_blt(__nm_bsub(t_58.clone(), t_52.clone()), t_57.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_59 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_51, ((__nm_btos(t_52)) as u64), ((__nm_btos(t_57)) as u64));
t_60 = __nm_bofu(((v_24) as u128));
t_61 = __nm_bofu((((x_59.len() as u64)) as u128));
t_62 = __nm_blt(t_60, t_61);
if (t_62) != 0 {
t_63 = Big::S(0i64);
t_64 = __nm_bofu(((v_24) as u128));
t_65 = __nm_bofu((((x_59.len() as u64)) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), Big::S(0i64))) | (((__nm_blt(t_65.clone(), t_63.clone())) | (__nm_blt(__nm_bsub(t_65.clone(), t_63.clone()), t_64.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_66 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_59.clone(), ((__nm_btos(t_63)) as u64), ((__nm_btos(t_64)) as u64));
} else {
r_66 = x_59.clone();
}
x_67 = r_66;
t_68 = __nm_bofu(((v_24) as u128));
t_69 = __nm_bofu((((x_59.len() as u64)) as u128));
t_70 = __nm_blt(t_68, t_69);
if (t_70) != 0 {
t_71 = __nm_bofu(((v_24) as u128));
t_72 = Big::S(-1i64);
t_73 = __nm_badd(t_71, t_72);
t_74 = __nm_bofu((((x_59.len() as u64)) as u128));
if (((__nm_blt(t_73.clone(), Big::S(0i64))) | (__nm_ble(t_74, t_73.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_75 = x_59[__nm_ix(((__nm_btos(t_73)) as u64))].clone();
t_76 = t_75.f_1.clone();
r_77 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_76)) };
} else {
r_77 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
x_78 = r_77;
t_79 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_80 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_14.clone(), t_79);
if (t_80) != 0 {
t_88 = { let __c0 = v_9; let __c1 = a0.f_1.clone(); let __c2 = a0.f_3.clone(); let __c3 = cp_11; let __c4 = cp_16; let __c5 = cp_26; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_l_81(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
r_89 = k_std_array_filter_b5f35768_u(t_88, x_67);
} else {
r_89 = x_67;
}
x_90 = r_89;
t_91 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_92 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_14, t_91);
t_93 = __nm_bofu((((x_90.len() as u64)) as u128));
t_94 = Big::S(0i64);
t_95 = k_std_eq_int_724c01e3_u(t_93, t_94);
{ let __nm_s = cp_40;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_97 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_96 = __f0.clone();
r_97 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_98 = ((t_95) & (r_97));
t_99 = ((t_92) & (t_98));
if (t_99) != 0 {
t_100 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_102 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_100)) };
} else {
t_101 = Tstd_Tuple2_12ff1483 { f_0: x_90, f_1: x_78 };
r_102 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_101)) };
}
r_104 = r_102;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_103 = __f0.clone();
r_104 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_103)) };
}
_ => {
__nm_trap();
}
}
}
r_105 = r_104;
}
_ => {
__nm_trap();
}
}
}
r_107 = r_105;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_106 = __f0.clone();
r_107 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_106)) };
}
_ => {
__nm_trap();
}
}
}
r_109 = r_107;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_108 = __f0.clone();
r_109 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
r_110 = r_109;
}
r_112 = r_110;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_111 = __f0.clone();
r_112 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_111)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_112;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_113 = __f0.clone();
r_114 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_113)) };
}
_ => {
__nm_trap();
}
}
}
return r_114;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_l_81(mut cp_82: Tstrata_types_TenantState, mut cp_83: Tstrata_types_Principal, mut cp_84: Tstrata_types_Timestamp, mut cp_85: Tstrata_types_LedgerOwner, mut cp_86: Tstrata_types_LedgerUnit, mut cp_87: Arc<str>, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_90159879_u(cp_82, cp_83, cp_84, cp_85, cp_86, cp_87, a0);
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerOwner, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>, mut a4: Tstd_Option_dc91a3d8, mut a5: Tstd_Option_e029f5cd, mut a6: u8, mut a7: Tstrata_types_Context) -> Tstrata_types_Result_306a0492 {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: u32 = 0u32;
let mut t_11: u32 = 0u32;
let mut t_12: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_13: u32 = 0u32;
let mut t_14: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut x_15: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut x_16: u32 = 0u32;
let mut t_17: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_18: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_19: u8 = 0u8;
let mut t_20: Tstd_Option_ddb9eb7d = Tstd_Option_ddb9eb7d::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_23: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
let mut t_24: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_25: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_26: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_27: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_28: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_29: u8 = 0u8;
let mut t_35: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut t_36: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_37: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut x_45: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut r_52: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_53: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: u8 = 0u8;
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_62: u64 = 0u64;
let mut r_63: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_64: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_65: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_66: u8 = 0u8;
let mut t_74: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>);
let mut r_75: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_76: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_77: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_78: u8 = 0u8;
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: u8 = 0u8;
let mut v_82: u64 = 0u64;
let mut r_83: u8 = 0u8;
let mut t_84: u8 = 0u8;
let mut t_85: u8 = 0u8;
let mut t_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_87: Tstd_Tuple2_12ff1483 = Tstd_Tuple2_12ff1483::__nm_zero();
let mut r_88: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_91: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_92: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_93: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_95: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut r_96: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_97: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_98: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
let mut v_99: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_100: Tstrata_types_Result_306a0492 = Tstrata_types_Result_306a0492::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a7.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a7.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(a1.clone())) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
t_6 = v_1.f_5.clone();
t_7 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_6, a2.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(a2);
r_96 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_9)) };
} else {
t_10 = k_strata_kernel_ledger_DEFAULT_ENTRY_PAGE_326dc0fb(0u8);
t_11 = k_strata_kernel_ledger_MAX_ENTRY_PAGE_d2daaf49(0u8);
t_12 = k_strata_kernel_ledger_page_d6bef7f7_u(a5, t_10, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_13 = __f0.clone();
t_14 = v_1.f_0.clone();
x_15 = k_strata_kernel_ledger_account_id_baae09fe_u(t_14, a1.clone(), a2.clone(), a3.clone());
x_16 = (v_13).wrapping_add(1u32);
t_17 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(x_15.clone())) };
t_18 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0.clone(), t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_ledger_header_1054e0dd_u(v_1.clone(), x_15.clone());
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_ddb9eb7d::C0 => {
if (a6) != 0 {
t_21 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_22 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_23 = Tstd_Tuple2_12ff1483 { f_0: t_21, f_1: t_22 };
r_25 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_23)) };
} else {
t_24 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_25 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_24)) };
}
r_91 = r_25;
}
__nm_Tstd_Option_ddb9eb7d::C1(__f0) => {
v_26 = __f0.clone();
t_27 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C2(x_15.clone(), a4.clone(), x_16)) };
t_28 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_27);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_29 = __f0.clone();
t_35 = { let __c0 = a4.clone(); (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_u_l_30(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
t_36 = k_strata_kernel_ledger_loaded_entries_697cb0d4_u(v_1.clone(), x_15);
x_37 = k_std_array_filter_b5f35768_u(t_35, t_36);
t_38 = Big::S(0i64);
t_39 = __nm_bofu((((x_37.len() as u64)) as u128));
t_40 = __nm_bofu(((v_13) as u128));
t_41 = Big::S(1i64);
t_42 = __nm_badd(t_40, t_41);
t_43 = k_std_int_min_dc475d91_u(t_39, t_42);
t_44 = __nm_bofu((((x_37.len() as u64)) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), t_38.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), t_38.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_45 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_37, ((__nm_btos(t_38)) as u64), ((__nm_btos(t_43)) as u64));
t_46 = __nm_bofu(((v_13) as u128));
t_47 = __nm_bofu((((x_45.len() as u64)) as u128));
t_48 = __nm_blt(t_46, t_47);
if (t_48) != 0 {
t_49 = Big::S(0i64);
t_50 = __nm_bofu(((v_13) as u128));
t_51 = __nm_bofu((((x_45.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), t_49.clone())) | (__nm_blt(__nm_bsub(t_51.clone(), t_49.clone()), t_50.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_52 = __nm_arr_slice("strata.kernel.ledger.read_entries", x_45.clone(), ((__nm_btos(t_49)) as u64), ((__nm_btos(t_50)) as u64));
} else {
r_52 = x_45.clone();
}
x_53 = r_52;
t_54 = __nm_bofu(((v_13) as u128));
t_55 = __nm_bofu((((x_45.len() as u64)) as u128));
t_56 = __nm_blt(t_54, t_55);
if (t_56) != 0 {
t_57 = __nm_bofu(((v_13) as u128));
t_58 = Big::S(-1i64);
t_59 = __nm_badd(t_57, t_58);
t_60 = __nm_bofu((((x_45.len() as u64)) as u128));
if (((__nm_blt(t_59.clone(), Big::S(0i64))) | (__nm_ble(t_60, t_59.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_entries", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_61 = x_45[__nm_ix(((__nm_btos(t_59)) as u64))].clone();
t_62 = t_61.f_1.clone();
r_63 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_62)) };
} else {
r_63 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
x_64 = r_63;
t_65 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_66 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_5.clone(), t_65);
if (t_66) != 0 {
t_74 = { let __c0 = v_1; let __c1 = a7.f_1.clone(); let __c2 = a7.f_3.clone(); let __c3 = a1; let __c4 = a2; let __c5 = a3; (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> u8 { k_strata_kernel_ledger_read_entries_5ca58da7_u_l_67(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> u8>) };
r_75 = k_std_array_filter_b5f35768_u(t_74, x_53);
} else {
r_75 = x_53;
}
x_76 = r_75;
t_77 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_78 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_5, t_77);
t_79 = __nm_bofu((((x_76.len() as u64)) as u128));
t_80 = Big::S(0i64);
t_81 = k_std_eq_int_724c01e3_u(t_79, t_80);
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_83 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_82 = __f0.clone();
r_83 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_84 = ((t_81) & (r_83));
t_85 = ((t_78) & (t_84));
if (t_85) != 0 {
t_86 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_88 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(t_86)) };
} else {
t_87 = Tstd_Tuple2_12ff1483 { f_0: x_76, f_1: x_64 };
r_88 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C0(t_87)) };
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_89 = __f0.clone();
r_90 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
r_93 = r_91;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_92 = __f0.clone();
r_93 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_92)) };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_93;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_94 = __f0.clone();
r_95 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
r_98 = r_96;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_97 = __f0.clone();
r_98 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_97)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_98;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_99 = __f0.clone();
r_100 = Tstrata_types_Result_306a0492 { v: Arc::new(__nm_Tstrata_types_Result_306a0492::C1(v_99)) };
}
_ => {
__nm_trap();
}
}
}
return r_100;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u_l_30(mut cp_31: Tstd_Option_dc91a3d8, mut a0: Tstrata_types_LedgerEntry) -> u8 {
let mut v_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut r_34: u8 = 0u8;
{ let __nm_s = cp_31;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_34 = 1u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_32 = __f0.clone();
t_33 = a0.f_1.clone();
r_34 = (((v_32) < (t_33)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_ledger_read_entries_5ca58da7_u_l_67(mut cp_68: Tstrata_types_TenantState, mut cp_69: Tstrata_types_Principal, mut cp_70: Tstrata_types_Timestamp, mut cp_71: Tstrata_types_LedgerOwner, mut cp_72: Tstrata_types_LedgerUnit, mut cp_73: Arc<str>, mut a0: Tstrata_types_LedgerEntry) -> u8 {
return k_strata_kernel_ledger_policy_entry_permit_90159879_u(cp_68, cp_69, cp_70, cp_71, cp_72, cp_73, a0);
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_0(mut cp_105: Tstrata_types_State, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>> {
return { let __c0 = cp_105; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_1(mut cp_103: Tstrata_types_State, mut cp_104: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>> {
return { let __c0 = cp_103; let __c1 = cp_104; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerOrder| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>> { k_strata_kernel_ledger_read_ranked_ee486932_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_2(mut cp_100: Tstrata_types_State, mut cp_101: Tstrata_types_LedgerUnit, mut cp_102: Arc<str>, mut a0: Tstrata_types_LedgerOrder) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>> {
return { let __c0 = cp_100; let __c1 = cp_101; let __c2 = cp_102; let __c3 = a0; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>> { k_strata_kernel_ledger_read_ranked_ee486932_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_3(mut cp_96: Tstrata_types_State, mut cp_97: Tstrata_types_LedgerUnit, mut cp_98: Arc<str>, mut cp_99: Tstrata_types_LedgerOrder, mut a0: u32) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>> {
return { let __c0 = cp_96; let __c1 = cp_97; let __c2 = cp_98; let __c3 = cp_99; let __c4 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b> { k_strata_kernel_ledger_read_ranked_ee486932_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_35(mut cp_37: Tstrata_types_LedgerUnit, mut cp_41: Arc<str>, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_36: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_42: u8 = 0u8;
t_36 = a0.f_2.clone();
t_38 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_36, cp_37);
t_39 = a0.f_3.clone();
t_40 = t_39.f_0.clone();
t_42 = __nm_seq(&*(t_40), &*(cp_41));
return ((t_38) & (t_42));
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_4(mut cp_91: Tstrata_types_State, mut cp_92: Tstrata_types_LedgerUnit, mut cp_93: Arc<str>, mut cp_94: Tstrata_types_LedgerOrder, mut cp_95: u32, mut a0: Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b> {
return { let __c0 = cp_91; let __c1 = cp_92; let __c2 = cp_93; let __c3 = cp_94; let __c4 = cp_95; let __c5 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_d6a6af9b { k_strata_kernel_ledger_read_ranked_ee486932_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b>) };
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_l_5(mut cp_6: Tstrata_types_State, mut cp_14: Tstrata_types_LedgerUnit, mut cp_18: Arc<str>, mut cp_19: Tstrata_types_LedgerOrder, mut cp_20: u32, mut cp_21: Tstd_Option_e029f5cd, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
let mut t_7: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_10: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_11: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_12: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_22: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
let mut v_23: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_24: u32 = 0u32;
let mut t_25: u32 = 0u32;
let mut t_26: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_27: u32 = 0u32;
let mut t_28: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_31: u32 = 0u32;
let mut t_32: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_33: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_34: u8 = 0u8;
let mut t_43: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_44: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_45: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_46: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>);
let mut x_47: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut x_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut x_57: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: u8 = 0u8;
let mut t_61: u32 = 0u32;
let mut r_62: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut x_63: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut x_68: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_69: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_71: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_72: u64 = 0u64;
let mut t_73: u64 = 0u64;
let mut t_75: Tstd_Option_775b794a = Tstd_Option_775b794a::__nm_zero();
let mut v_76: Tstrata_types_LedgerAccountRank = Tstrata_types_LedgerAccountRank::__nm_zero();
let mut r_77: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_78: Tstd_Tuple2_7b8fa3eb = Tstd_Tuple2_7b8fa3eb::__nm_zero();
let mut v_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_80: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_81: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_82: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_83: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_84: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_85: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_86: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_87: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_88: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
t_7 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_6.clone(), a0.clone());
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_8 = __f0.clone();
t_9 = a0.f_1.clone();
t_10 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_11 = k_strata_kernel_ledger_may_read_98ad4855_u(v_8.clone(), t_9, t_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_12 = __f0.clone();
t_13 = v_8.f_5.clone();
t_15 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_13, cp_14.clone());
t_16 = ((t_15) ^ (1u8));
if (t_16) != 0 {
t_17 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(cp_14);
r_86 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(t_17)) };
} else {
t_22 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u(cp_14.clone(), cp_18.clone(), cp_19.clone(), cp_20, cp_21.clone());
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstrata_types_Result_2444e8aa::C0(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_25 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_26 = k_strata_kernel_ledger_page_d6bef7f7_u(cp_21, t_24, t_25);
{ let __nm_s = t_26;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_27 = __f0.clone();
t_28 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_29 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_12, t_28);
if (t_29) != 0 {
r_81 = k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u(cp_6, v_8, cp_14, cp_18, cp_19, cp_20, v_27, a0);
} else {
t_30 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_18.clone());
t_31 = (v_27).wrapping_add(1u32);
t_32 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(cp_14.clone(), t_30, cp_19.clone(), cp_20, t_31)) };
t_33 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_6, t_32);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_34 = __f0.clone();
t_43 = { let __c0 = cp_14; let __c1 = cp_18; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_ee486932_l_35(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_44 = k_strata_kernel_ledger_accounts_of_61d914fc(v_8);
x_45 = k_std_array_filter_aa6cae92_u(t_43, t_44);
t_46 = k_strata_kernel_ledger_rank_order_8a7075c3(cp_19);
x_47 = k_std_array_sort_9d006eff_u(t_46, x_45);
x_48 = __nm_bofu((((x_47.len() as u64)) as u128));
t_49 = __nm_bofu(((cp_20) as u128));
x_50 = k_std_int_min_dc475d91_u(t_49, x_48.clone());
t_51 = __nm_bsub(x_48, x_50.clone());
t_52 = __nm_bofu(((v_27) as u128));
t_53 = Big::S(1i64);
t_54 = __nm_badd(t_52, t_53);
t_55 = k_std_int_min_dc475d91_u(t_51, t_54);
t_56 = __nm_bofu((((x_47.len() as u64)) as u128));
if (((__nm_blt(x_50.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), x_50.clone())) | (__nm_blt(__nm_bsub(t_56.clone(), x_50.clone()), t_55.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_57 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_47, ((__nm_btos(x_50)) as u64), ((__nm_btos(t_55)) as u64));
x_58 = __nm_bofu((((x_57.len() as u64)) as u128));
t_59 = __nm_bofu(((v_27) as u128));
t_60 = __nm_blt(t_59, x_58.clone());
if (t_60) != 0 {
t_61 = (cp_20).wrapping_add(v_27);
r_62 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(t_61)) };
} else {
r_62 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}
x_63 = r_62;
t_64 = Big::S(0i64);
t_65 = __nm_bofu(((v_27) as u128));
t_66 = k_std_int_min_dc475d91_u(x_58, t_65);
t_67 = __nm_bofu((((x_57.len() as u64)) as u128));
if (((__nm_blt(t_64.clone(), Big::S(0i64))) | (((__nm_blt(t_66.clone(), Big::S(0i64))) | (((__nm_blt(t_67.clone(), t_64.clone())) | (__nm_blt(__nm_bsub(t_67.clone(), t_64.clone()), t_66.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_68 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_57, ((__nm_btos(t_64)) as u64), ((__nm_btos(t_66)) as u64));
t_69 = Arc::new(Vec::<Tstrata_types_LedgerAccountRank>::new());
t_70 = t_69;
t_72 = 0u64;
t_73 = (x_68.len() as u64);
'l_L_74: loop {
__nm_tick("strata.kernel.ledger.read_ranked");
if ((((t_72) >= (t_73)) as u8)) != 0 {
break 'l_L_74;
} else {
}
t_71 = x_68[__nm_ix(t_72)].clone();
t_75 = k_strata_kernel_ledger_rank_row_d99bd86d(t_71);
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstd_Option_775b794a::C0 => {
r_77 = t_70;
}
__nm_Tstd_Option_775b794a::C1(__f0) => {
v_76 = __f0.clone();
r_77 = { let mut __t = t_70; let __v = v_76; __nm_push("strata.kernel.ledger.read_ranked", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_70 = r_77;
t_72 = (t_72).wrapping_add(1u64);
}
t_78 = Tstd_Tuple2_7b8fa3eb { f_0: t_70, f_1: x_63 };
r_80 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C0(t_78)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_79 = __f0.clone();
r_80 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_80;
}
r_83 = r_81;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_82 = __f0.clone();
r_83 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_2444e8aa::C1(__f0) => {
v_84 = __f0.clone();
r_85 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_84)) };
}
_ => {
__nm_trap();
}
}
}
r_86 = r_85;
}
r_88 = r_86;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_87 = __f0.clone();
r_88 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_87)) };
}
_ => {
__nm_trap();
}
}
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_89 = __f0.clone();
r_90 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
return r_90;
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerUnit, mut a2: Arc<str>, mut a3: Tstrata_types_LedgerOrder, mut a4: u32, mut a5: Tstd_Option_e029f5cd, mut a6: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_10: Tstrata_types_Result_2444e8aa = Tstrata_types_Result_2444e8aa::__nm_zero();
let mut v_11: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_12: u32 = 0u32;
let mut t_13: u32 = 0u32;
let mut t_14: Tstrata_types_Result_3de91a2c = Tstrata_types_Result_3de91a2c::__nm_zero();
let mut v_15: u32 = 0u32;
let mut t_16: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_19: u32 = 0u32;
let mut t_20: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_21: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_22: u8 = 0u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_32: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_33: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_34: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>);
let mut x_35: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut x_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut x_45: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: u32 = 0u32;
let mut r_50: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut x_51: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut x_56: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_59: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Tstd_Option_775b794a = Tstd_Option_775b794a::__nm_zero();
let mut v_64: Tstrata_types_LedgerAccountRank = Tstrata_types_LedgerAccountRank::__nm_zero();
let mut r_65: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_66: Tstd_Tuple2_7b8fa3eb = Tstd_Tuple2_7b8fa3eb::__nm_zero();
let mut v_67: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_68: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_69: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_74: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_76: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_77: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_78: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a6.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a6.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
t_6 = v_1.f_5.clone();
t_7 = k_strata_kernel_ledger_unit_declared_32f837ff_u(t_6, a1.clone());
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = k_strata_kernel_ledger_unknown_unit_43b9c2e9(a1);
r_74 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(t_9)) };
} else {
t_10 = k_strata_kernel_ledger_ranked_needs_6097b1c5_u(a1.clone(), a2.clone(), a3.clone(), a4, a5.clone());
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_2444e8aa::C0(__f0) => {
v_11 = __f0.clone();
t_12 = k_strata_kernel_ledger_DEFAULT_RANK_PAGE_a016ac15(0u8);
t_13 = k_strata_kernel_ledger_MAX_RANK_PAGE_412b4a8c(0u8);
t_14 = k_strata_kernel_ledger_page_d6bef7f7_u(a5, t_12, t_13);
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3de91a2c::C0(__f0) => {
v_15 = __f0.clone();
t_16 = Tstrata_kernel_ledger_Reach { v: Arc::new(__nm_Tstrata_kernel_ledger_Reach::C1) };
t_17 = k_strata_kernel_ledger_Reach_eq_a68607cf_u(v_5, t_16);
if (t_17) != 0 {
r_69 = k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u(a0, v_1, a1, a2, a3, a4, v_15, a6);
} else {
t_18 = k_strata_kernel_ledger_scope_value_6b18bec3(a2.clone());
t_19 = (v_15).wrapping_add(1u32);
t_20 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(a1.clone(), t_18, a3.clone(), a4, t_19)) };
t_21 = k_strata_kernel_ledger_require_9c7d9cc1_u(a0, t_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_22 = __f0.clone();
t_31 = { let __c0 = a1; let __c1 = a2; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_ee486932_u_l_23(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_32 = k_strata_kernel_ledger_accounts_of_61d914fc(v_1);
x_33 = k_std_array_filter_aa6cae92_u(t_31, t_32);
t_34 = k_strata_kernel_ledger_rank_order_8a7075c3(a3);
x_35 = k_std_array_sort_9d006eff_u(t_34, x_33);
x_36 = __nm_bofu((((x_35.len() as u64)) as u128));
t_37 = __nm_bofu(((a4) as u128));
x_38 = k_std_int_min_dc475d91_u(t_37, x_36.clone());
t_39 = __nm_bsub(x_36, x_38.clone());
t_40 = __nm_bofu(((v_15) as u128));
t_41 = Big::S(1i64);
t_42 = __nm_badd(t_40, t_41);
t_43 = k_std_int_min_dc475d91_u(t_39, t_42);
t_44 = __nm_bofu((((x_35.len() as u64)) as u128));
if (((__nm_blt(x_38.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), x_38.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), x_38.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_45 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_35, ((__nm_btos(x_38)) as u64), ((__nm_btos(t_43)) as u64));
x_46 = __nm_bofu((((x_45.len() as u64)) as u128));
t_47 = __nm_bofu(((v_15) as u128));
t_48 = __nm_blt(t_47, x_46.clone());
if (t_48) != 0 {
t_49 = (a4).wrapping_add(v_15);
r_50 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(t_49)) };
} else {
r_50 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}
x_51 = r_50;
t_52 = Big::S(0i64);
t_53 = __nm_bofu(((v_15) as u128));
t_54 = k_std_int_min_dc475d91_u(x_46, t_53);
t_55 = __nm_bofu((((x_45.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(t_54.clone(), Big::S(0i64))) | (((__nm_blt(t_55.clone(), t_52.clone())) | (__nm_blt(__nm_bsub(t_55.clone(), t_52.clone()), t_54.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_56 = __nm_arr_slice("strata.kernel.ledger.read_ranked", x_45, ((__nm_btos(t_52)) as u64), ((__nm_btos(t_54)) as u64));
t_57 = Arc::new(Vec::<Tstrata_types_LedgerAccountRank>::new());
t_58 = t_57;
t_60 = 0u64;
t_61 = (x_56.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.ledger.read_ranked");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = x_56[__nm_ix(t_60)].clone();
t_63 = k_strata_kernel_ledger_rank_row_d99bd86d(t_59);
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstd_Option_775b794a::C0 => {
r_65 = t_58;
}
__nm_Tstd_Option_775b794a::C1(__f0) => {
v_64 = __f0.clone();
r_65 = { let mut __t = t_58; let __v = v_64; __nm_push("strata.kernel.ledger.read_ranked", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_58 = r_65;
t_60 = (t_60).wrapping_add(1u64);
}
t_66 = Tstd_Tuple2_7b8fa3eb { f_0: t_58, f_1: x_51 };
r_68 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C0(t_66)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_67 = __f0.clone();
r_68 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
r_71 = r_69;
}
__nm_Tstrata_types_Result_3de91a2c::C1(__f0) => {
v_70 = __f0.clone();
r_71 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_2444e8aa::C1(__f0) => {
v_72 = __f0.clone();
r_73 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_72)) };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
r_76 = r_74;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_75 = __f0.clone();
r_76 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_76;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_77 = __f0.clone();
r_78 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_77)) };
}
_ => {
__nm_trap();
}
}
}
return r_78;
}

pub fn k_strata_kernel_ledger_read_ranked_ee486932_u_l_23(mut cp_25: Tstrata_types_LedgerUnit, mut cp_29: Arc<str>, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_24: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_30: u8 = 0u8;
t_24 = a0.f_2.clone();
t_26 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_24, cp_25);
t_27 = a0.f_3.clone();
t_28 = t_27.f_0.clone();
t_30 = __nm_seq(&*(t_28), &*(cp_29));
return ((t_26) & (t_30));
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>, mut a4: Tstrata_types_LedgerOrder, mut a5: u32, mut a6: u32, mut a7: Tstrata_types_Context) -> Tstrata_types_Result_d6a6af9b {
let mut t_0: u32 = 0u32;
let mut x_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut x_5: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: u64 = 0u64;
let mut x_8: u64 = 0u64;
let mut t_102: Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b> = (Arc::new(|_p0: u64| -> Tstrata_types_Result_d6a6af9b { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b>);
t_0 = k_strata_kernel_limits_MAX_LEDGER_RANK_SCA_a60fe8a0(0u8);
x_1 = ((t_0) as u64);
t_2 = ((a5) as u64);
t_3 = ((a6) as u64);
t_4 = (t_2).wrapping_add(t_3);
x_5 = (t_4).wrapping_add(1u64);
t_6 = (((x_5) < (x_1)) as u8);
if (t_6) != 0 {
r_7 = x_5;
} else {
r_7 = x_1;
}
x_8 = r_7;
t_102 = { let __c0 = a0; let __c1 = a2; let __c2 = a3; let __c3 = a4; let __c4 = a1; let __c5 = a7.f_1.clone(); let __c6 = a7.f_3.clone(); let __c7 = x_5; let __c8 = a5; let __c9 = a6; let __c10 = x_1; (Arc::new(move |_a0: u64| -> Tstrata_types_Result_d6a6af9b { k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_9(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), __c7.clone(), __c8.clone(), __c9.clone(), __c10.clone(), _a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b>) };
return (&*(t_102))(x_8);
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_19(mut cp_21: Tstrata_types_LedgerUnit, mut cp_25: Arc<str>, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_20: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_26: u8 = 0u8;
t_20 = a0.f_2.clone();
t_22 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_20, cp_21);
t_23 = a0.f_3.clone();
t_24 = t_23.f_0.clone();
t_26 = __nm_seq(&*(t_24), &*(cp_25));
return ((t_22) & (t_26));
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_42(mut cp_43: Tstrata_types_TenantState, mut cp_44: Tstrata_types_Principal, mut cp_45: Tstrata_types_Timestamp, mut a0: Tstrata_types_LedgerAccount) -> u8 {
let mut t_46: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_47: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_48: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
t_46 = a0.f_1.clone();
t_47 = a0.f_2.clone();
t_48 = a0.f_3.clone();
t_49 = t_48.f_0.clone();
return k_strata_kernel_ledger_policy_account_perm_667cf088_u(cp_43, cp_44, cp_45, t_46, t_47, t_49);
}

pub fn k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_9(mut cp_10: Tstrata_types_State, mut cp_11: Tstrata_types_LedgerUnit, mut cp_12: Arc<str>, mut cp_14: Tstrata_types_LedgerOrder, mut cp_28: Tstrata_types_TenantState, mut cp_50: Tstrata_types_Principal, mut cp_51: Tstrata_types_Timestamp, mut cp_56: u64, mut cp_59: u32, mut cp_61: u32, mut cp_87: u64, mut a0: u64) -> Tstrata_types_Result_d6a6af9b {
let mut t_13: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_15: u32 = 0u32;
let mut t_16: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_17: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_18: u8 = 0u8;
let mut t_27: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut t_29: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut x_30: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Arc<dyn Fn(Tstrata_types_LedgerAccount) -> Tstd_Ordering>>);
let mut x_32: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: u64 = 0u64;
let mut x_35: u8 = 0u8;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut x_41: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_52: Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8> = (Arc::new(|_p0: Tstrata_types_LedgerAccount| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>);
let mut x_53: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut x_55: u64 = 0u64;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_60: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_63: u64 = 0u64;
let mut t_64: u8 = 0u8;
let mut t_65: u32 = 0u32;
let mut r_66: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut x_67: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_68: Big = Big::default();
let mut t_69: Big = Big::default();
let mut x_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: Big = Big::default();
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut x_76: Arc<Vec<Tstrata_types_LedgerAccount>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_78: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_79: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut t_83: Tstd_Option_775b794a = Tstd_Option_775b794a::__nm_zero();
let mut v_84: Tstrata_types_LedgerAccountRank = Tstrata_types_LedgerAccountRank::__nm_zero();
let mut r_85: Arc<Vec<Tstrata_types_LedgerAccountRank>> = Arc::new(Vec::new());
let mut t_86: Tstd_Tuple2_7b8fa3eb = Tstd_Tuple2_7b8fa3eb::__nm_zero();
let mut t_88: u8 = 0u8;
let mut t_89: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_95: u64 = 0u64;
let mut t_96: u8 = 0u8;
let mut r_97: u64 = 0u64;
let mut r_98: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut r_99: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut v_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstrata_types_Result_d6a6af9b = Tstrata_types_Result_d6a6af9b::__nm_zero();
let mut slf: Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b> = (Arc::new(|_p0: u64| -> Tstrata_types_Result_d6a6af9b { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b>);
slf = { let __c0 = cp_10.clone(); let __c1 = cp_11.clone(); let __c2 = cp_12.clone(); let __c3 = cp_14.clone(); let __c4 = cp_28.clone(); let __c5 = cp_50.clone(); let __c6 = cp_51.clone(); let __c7 = cp_56; let __c8 = cp_59; let __c9 = cp_61; let __c10 = cp_87; (Arc::new(move |_a0: u64| -> Tstrata_types_Result_d6a6af9b { k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_9(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), __c6.clone(), __c7.clone(), __c8.clone(), __c9.clone(), __c10.clone(), _a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Result_d6a6af9b>) };
t_13 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_12.clone());
t_15 = ((a0) as u32);
t_16 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C3(cp_11.clone(), t_13, cp_14.clone(), 0u32, t_15)) };
t_17 = k_strata_kernel_ledger_require_9c7d9cc1_u(cp_10, t_16);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_18 = __f0.clone();
t_27 = { let __c0 = cp_11; let __c1 = cp_12; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_19(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
t_29 = k_strata_kernel_ledger_accounts_of_61d914fc(cp_28.clone());
x_30 = k_std_array_filter_aa6cae92_u(t_27, t_29);
t_31 = k_strata_kernel_ledger_rank_order_8a7075c3(cp_14);
x_32 = k_std_array_sort_9d006eff_u(t_31, x_30);
t_33 = __nm_bofu((((x_32.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_33.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_34 = ((__nm_btos(t_33)) as u64);
x_35 = (((t_34) < (a0)) as u8);
t_36 = Big::S(0i64);
t_37 = __nm_bofu((((x_32.len() as u64)) as u128));
t_38 = __nm_bofu(((a0) as u128));
t_39 = k_std_int_min_dc475d91_u(t_37, t_38);
t_40 = __nm_bofu((((x_32.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_36.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_36.clone()), t_39.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_41 = __nm_arr_slice("strata.kernel.ledger.read_ranked_filtered", x_32, ((__nm_btos(t_36)) as u64), ((__nm_btos(t_39)) as u64));
t_52 = { let __c0 = cp_28; let __c1 = cp_50; let __c2 = cp_51; (Arc::new(move |_a0: Tstrata_types_LedgerAccount| -> u8 { k_strata_kernel_ledger_read_ranked_filtere_bbd3647e_u_l_42(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerAccount) -> u8>) };
x_53 = k_std_array_filter_aa6cae92_u(t_52, x_41);
t_54 = __nm_bofu((((x_53.len() as u64)) as u128));
if (((__nm_blt(t_54.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_54.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_55 = ((__nm_btos(t_54)) as u64);
t_57 = (((x_55) >= (cp_56)) as u8);
t_58 = ((t_57) | (x_35));
if (t_58) != 0 {
t_60 = ((cp_59) as u64);
t_62 = ((cp_61) as u64);
t_63 = (t_60).wrapping_add(t_62);
t_64 = (((x_55) > (t_63)) as u8);
if (t_64) != 0 {
t_65 = (cp_59).wrapping_add(cp_61);
r_66 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C1(t_65)) };
} else {
r_66 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
}
x_67 = r_66;
t_68 = __nm_bofu(((cp_59) as u128));
t_69 = __nm_bofu((((x_53.len() as u64)) as u128));
x_70 = k_std_int_min_dc475d91_u(t_68, t_69);
t_71 = __nm_bofu((((x_53.len() as u64)) as u128));
t_72 = __nm_bsub(t_71, x_70.clone());
t_73 = __nm_bofu(((cp_61) as u128));
t_74 = k_std_int_min_dc475d91_u(t_72, t_73);
t_75 = __nm_bofu((((x_53.len() as u64)) as u128));
if (((__nm_blt(x_70.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), x_70.clone())) | (__nm_blt(__nm_bsub(t_75.clone(), x_70.clone()), t_74.clone())))))))) != 0 {
__nm_fail("strata.kernel.ledger.read_ranked_filtered", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_76 = __nm_arr_slice("strata.kernel.ledger.read_ranked_filtered", x_53, ((__nm_btos(x_70)) as u64), ((__nm_btos(t_74)) as u64));
t_77 = Arc::new(Vec::<Tstrata_types_LedgerAccountRank>::new());
t_78 = t_77;
t_80 = 0u64;
t_81 = (x_76.len() as u64);
'l_L_82: loop {
__nm_tick("strata.kernel.ledger.read_ranked_filtered");
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = x_76[__nm_ix(t_80)].clone();
t_83 = k_strata_kernel_ledger_rank_row_d99bd86d(t_79);
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstd_Option_775b794a::C0 => {
r_85 = t_78;
}
__nm_Tstd_Option_775b794a::C1(__f0) => {
v_84 = __f0.clone();
r_85 = { let mut __t = t_78; let __v = v_84; __nm_push("strata.kernel.ledger.read_ranked_filtered", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_78 = r_85;
t_80 = (t_80).wrapping_add(1u64);
}
t_86 = Tstd_Tuple2_7b8fa3eb { f_0: t_78, f_1: x_67 };
r_99 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C0(t_86)) };
} else {
t_88 = (((a0) >= (cp_87)) as u8);
if (t_88) != 0 {
t_89 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_90 = __nm_bofu(((cp_87) as u128));
t_91 = __nm_bdec(t_90);
t_92 = __nm_cat(&*(Arc::<str>::from("scan-bound-exceeded: the listing examined ")), &*(t_91));
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" accounts and has not found a page the reader may read")));
t_94 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_89, Arc::<str>::from("ledger:scan-bound-exceeded"), t_93);
r_98 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(t_94)) };
} else {
x_95 = (a0).wrapping_mul(2u64);
t_96 = (((x_95) < (cp_87)) as u8);
if (t_96) != 0 {
r_97 = x_95;
} else {
r_97 = cp_87;
}
r_98 = (&*(slf))(r_97);
}
r_99 = r_98;
}
r_101 = r_99;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_100 = __f0.clone();
r_101 = Tstrata_types_Result_d6a6af9b { v: Arc::new(__nm_Tstrata_types_Result_d6a6af9b::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
return r_101;
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_0(mut cp_96: Tstrata_types_State, mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>> {
return { let __c0 = cp_96; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_1(mut cp_94: Tstrata_types_State, mut cp_95: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>> {
return { let __c0 = cp_94; let __c1 = cp_95; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> { k_strata_kernel_ledger_read_tree_balance_5274675e_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_2(mut cp_91: Tstrata_types_State, mut cp_92: Tstrata_types_LedgerPoolName, mut cp_93: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6> {
return { let __c0 = cp_91; let __c1 = cp_92; let __c2 = cp_93; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_18778fd6 { k_strata_kernel_ledger_read_tree_balance_5274675e_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_18778fd6>) };
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_3(mut cp_4: Tstrata_types_State, mut cp_8: Tstrata_types_LedgerPoolName, mut cp_30: Tstrata_types_LedgerUnit, mut cp_31: Arc<str>, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut x_5: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_7: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_17: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_18: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut t_19: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_20: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_21: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut v_25: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_26: i64 = 0i64;
let mut x_27: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_28: u8 = 0u8;
let mut t_29: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_32: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_33: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_34: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_35: i64 = 0i64;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: u8 = 0u8;
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: i64 = 0i64;
let mut t_53: u8 = 0u8;
let mut r_54: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_55: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut r_56: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_60: Arc<dyn Fn(Tstrata_types_Check) -> u8> = (Arc::new(|_p0: Tstrata_types_Check| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>);
let mut t_61: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_62: u8 = 0u8;
let mut r_63: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut r_64: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut x_67: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_68: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_69: i64 = 0i64;
let mut x_70: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_71: u8 = 0u8;
let mut t_72: u8 = 0u8;
let mut t_73: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_74: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_75: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_76: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_77: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_78: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_79: u64 = 0u64;
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut t_82: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_83: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_84: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_85: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_88: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_89: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_90: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
x_5 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_4.clone(), a0.clone());
{ let __nm_s = x_5;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_5.clone();
t_9 = k_strata_kernel_ledger_pool_declared_83f7135b_u(t_7, cp_8.clone());
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_12 = cp_8.f_0.clone();
t_13 = __nm_cat(&*(Arc::<str>::from("the tenant declares no ledger pool ")), &*(t_12));
t_14 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_11, Arc::<str>::from("ledger:unknown-owner"), t_13);
r_88 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_14)) };
} else {
t_15 = v_6.f_5.clone();
t_16 = k_strata_kernel_ledger_pool_tree_a1314f42_u(t_15, cp_8.clone());
t_17 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C0) };
t_18 = Tstd_Tuple3_0c7f3404 { f_0: (0u64 as i64), f_1: t_17, f_2: 0u8 };
t_19 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_18)) };
t_20 = t_19;
t_22 = 0u64;
t_23 = (t_16.len() as u64);
'l_L_24: loop {
__nm_tick("strata.kernel.ledger.read_tree_balance");
if ((((t_22) >= (t_23)) as u8)) != 0 {
break 'l_L_24;
} else {
}
t_21 = t_16[__nm_ix(t_22)].clone();
{ let __nm_s = t_20.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_25 = __f0.clone();
x_26 = v_25.f_0.clone();
x_27 = v_25.f_1.clone();
x_28 = v_25.f_2.clone();
t_29 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(t_21.clone())) };
t_32 = k_strata_kernel_ledger_read_balance_ba483680_u(cp_4.clone(), t_29, cp_30.clone(), cp_31.clone(), 0u8, a0.clone());
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_18778fd6::C0(__f0) => {
v_33 = __f0.clone();
t_34 = v_33.f_2.clone();
x_35 = t_34.f_0.clone();
t_36 = __nm_bofs(((x_26) as i128));
t_37 = __nm_bofs(((x_35) as i128));
t_38 = __nm_badd(t_36, t_37);
t_39 = Big::S(-9223372036854775808i64);
t_40 = __nm_blt(t_38, t_39);
t_41 = Big::S(9223372036854775807i64);
t_42 = __nm_bofs(((x_26) as i128));
t_43 = __nm_bofs(((x_35) as i128));
t_44 = __nm_badd(t_42, t_43);
t_45 = __nm_blt(t_41, t_44);
t_46 = ((t_40) | (t_45));
if (t_46) != 0 {
t_47 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_48 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_47, Arc::<str>::from("ledger:invalid-amount"), Arc::<str>::from("the balance of the tree is out of range"));
r_56 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(t_48)) };
} else {
t_49 = __nm_bofs(((x_26) as i128));
t_50 = __nm_bofs(((x_35) as i128));
t_51 = __nm_badd(t_49, t_50);
if (((__nm_blt(t_51.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_51.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_tree_balance", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_52 = ((__nm_btos(t_51)) as i64);
t_53 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_21, cp_8.clone());
if (t_53) != 0 {
r_54 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C1(v_33)) };
} else {
r_54 = x_27;
}
t_55 = Tstd_Tuple3_0c7f3404 { f_0: t_52, f_1: r_54, f_2: 1u8 };
r_56 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_55)) };
}
r_64 = r_56;
}
__nm_Tstrata_types_Result_18778fd6::C1(__f0) => {
v_57 = __f0.clone();
t_60 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_ledger_read_tree_balance_5274675e_l_58(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_61 = v_57.f_2.clone();
t_62 = k_std_array_any_09d4ded0_u(t_60, t_61);
if (t_62) != 0 {
r_63 = t_20;
} else {
r_63 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(v_57)) };
}
r_64 = r_63;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_65 = __f0.clone();
r_66 = t_20;
}
_ => {
__nm_trap();
}
}
}
t_20 = r_66;
t_22 = (t_22).wrapping_add(1u64);
}
x_67 = t_20;
{ let __nm_s = x_67;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_68 = __f0.clone();
x_69 = v_68.f_0.clone();
x_70 = v_68.f_1.clone();
x_71 = v_68.f_2.clone();
t_72 = ((x_71) ^ (1u8));
if (t_72) != 0 {
t_73 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_85 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_73)) };
} else {
t_74 = v_6.f_0.clone();
t_75 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(cp_8)) };
t_76 = k_strata_kernel_ledger_account_id_baae09fe_u(t_74, t_75, cp_30.clone(), cp_31.clone());
t_77 = Tstrata_types_LedgerAmount { f_0: x_69 };
{ let __nm_s = x_70;
match &*__nm_s.v {
__nm_Tstd_Option_75a97625::C0 => {
r_79 = 0u64;
}
__nm_Tstd_Option_75a97625::C1(__f0) => {
v_78 = __f0.clone();
r_79 = v_78.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
t_80 = __nm_seq(&*(cp_31.clone()), &*(Arc::<str>::from("")));
t_81 = ((t_80) ^ (1u8));
if (t_81) != 0 {
t_82 = k_strata_kernel_ledger_scope_value_6b18bec3(cp_31);
r_83 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_82)) };
} else {
r_83 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}
t_84 = Tstrata_types_LedgerBalance { f_0: t_76, f_1: cp_30, f_2: t_77, f_3: r_79, f_4: r_83 };
r_85 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_84)) };
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_86 = __f0.clone();
r_87 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_86)) };
}
_ => {
__nm_trap();
}
}
}
r_88 = r_87;
}
r_90 = r_88;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_89 = __f0.clone();
r_90 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_89)) };
}
_ => {
__nm_trap();
}
}
}
return r_90;
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_l_58(mut a0: Tstrata_types_Check) -> u8 {
let mut t_59: Arc<str> = Arc::<str>::from("");
t_59 = a0.f_0.clone();
return __nm_seq(&*(t_59), &*(Arc::<str>::from("ledger:unknown-account")));
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>, mut a4: Tstrata_types_Context) -> Tstrata_types_Result_18778fd6 {
let mut x_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_11: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_12: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut t_13: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_14: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut t_15: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut v_19: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_20: i64 = 0i64;
let mut x_21: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_22: u8 = 0u8;
let mut t_23: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_24: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_25: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut t_26: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_27: i64 = 0i64;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: i64 = 0i64;
let mut t_45: u8 = 0u8;
let mut r_46: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut t_47: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut r_48: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_Check) -> u8> = (Arc::new(|_p0: Tstrata_types_Check| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>);
let mut t_53: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_54: u8 = 0u8;
let mut r_55: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut r_56: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_58: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut x_59: Tstrata_types_Result_8d16c8ab = Tstrata_types_Result_8d16c8ab::__nm_zero();
let mut v_60: Tstd_Tuple3_0c7f3404 = Tstd_Tuple3_0c7f3404::__nm_zero();
let mut x_61: i64 = 0i64;
let mut x_62: Tstd_Option_75a97625 = Tstd_Option_75a97625::__nm_zero();
let mut x_63: u8 = 0u8;
let mut t_64: u8 = 0u8;
let mut t_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_66: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_67: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_68: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_69: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_70: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_71: u64 = 0u64;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut t_74: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_75: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_76: Tstrata_types_LedgerBalance = Tstrata_types_LedgerBalance::__nm_zero();
let mut r_77: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_78: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_79: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut r_80: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
let mut v_81: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_82: Tstrata_types_Result_18778fd6 = Tstrata_types_Result_18778fd6::__nm_zero();
x_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0.clone(), a4.clone());
{ let __nm_s = x_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_5.clone();
t_3 = k_strata_kernel_ledger_pool_declared_83f7135b_u(t_2, a1.clone());
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
t_5 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_6 = a1.f_0.clone();
t_7 = __nm_cat(&*(Arc::<str>::from("the tenant declares no ledger pool ")), &*(t_6));
t_8 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_5, Arc::<str>::from("ledger:unknown-owner"), t_7);
r_80 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_8)) };
} else {
t_9 = v_1.f_5.clone();
t_10 = k_strata_kernel_ledger_pool_tree_a1314f42_u(t_9, a1.clone());
t_11 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C0) };
t_12 = Tstd_Tuple3_0c7f3404 { f_0: (0u64 as i64), f_1: t_11, f_2: 0u8 };
t_13 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_12)) };
t_14 = t_13;
t_16 = 0u64;
t_17 = (t_10.len() as u64);
'l_L_18: loop {
__nm_tick("strata.kernel.ledger.read_tree_balance");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_10[__nm_ix(t_16)].clone();
{ let __nm_s = t_14.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_19 = __f0.clone();
x_20 = v_19.f_0.clone();
x_21 = v_19.f_1.clone();
x_22 = v_19.f_2.clone();
t_23 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(t_15.clone())) };
t_24 = k_strata_kernel_ledger_read_balance_ba483680_u(a0.clone(), t_23, a2.clone(), a3.clone(), 0u8, a4.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstrata_types_Result_18778fd6::C0(__f0) => {
v_25 = __f0.clone();
t_26 = v_25.f_2.clone();
x_27 = t_26.f_0.clone();
t_28 = __nm_bofs(((x_20) as i128));
t_29 = __nm_bofs(((x_27) as i128));
t_30 = __nm_badd(t_28, t_29);
t_31 = Big::S(-9223372036854775808i64);
t_32 = __nm_blt(t_30, t_31);
t_33 = Big::S(9223372036854775807i64);
t_34 = __nm_bofs(((x_20) as i128));
t_35 = __nm_bofs(((x_27) as i128));
t_36 = __nm_badd(t_34, t_35);
t_37 = __nm_blt(t_33, t_36);
t_38 = ((t_32) | (t_37));
if (t_38) != 0 {
t_39 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C22) };
t_40 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_39, Arc::<str>::from("ledger:invalid-amount"), Arc::<str>::from("the balance of the tree is out of range"));
r_48 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(t_40)) };
} else {
t_41 = __nm_bofs(((x_20) as i128));
t_42 = __nm_bofs(((x_27) as i128));
t_43 = __nm_badd(t_41, t_42);
if (((__nm_blt(t_43.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_43.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.read_tree_balance", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_44 = ((__nm_btos(t_43)) as i64);
t_45 = k_strata_types_LedgerPoolName_eq_c1f66e0f_u(t_15, a1.clone());
if (t_45) != 0 {
r_46 = Tstd_Option_75a97625 { v: Arc::new(__nm_Tstd_Option_75a97625::C1(v_25)) };
} else {
r_46 = x_21;
}
t_47 = Tstd_Tuple3_0c7f3404 { f_0: t_44, f_1: r_46, f_2: 1u8 };
r_48 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C0(t_47)) };
}
r_56 = r_48;
}
__nm_Tstrata_types_Result_18778fd6::C1(__f0) => {
v_49 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_Check| -> u8 { k_strata_kernel_ledger_read_tree_balance_5274675e_u_l_50(_a0) }) as Arc<dyn Fn(Tstrata_types_Check) -> u8>) };
t_53 = v_49.f_2.clone();
t_54 = k_std_array_any_09d4ded0_u(t_52, t_53);
if (t_54) != 0 {
r_55 = t_14;
} else {
r_55 = Tstrata_types_Result_8d16c8ab { v: Arc::new(__nm_Tstrata_types_Result_8d16c8ab::C1(v_49)) };
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_57 = __f0.clone();
r_58 = t_14;
}
_ => {
__nm_trap();
}
}
}
t_14 = r_58;
t_16 = (t_16).wrapping_add(1u64);
}
x_59 = t_14;
{ let __nm_s = x_59;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8d16c8ab::C0(__f0) => {
v_60 = __f0.clone();
x_61 = v_60.f_0.clone();
x_62 = v_60.f_1.clone();
x_63 = v_60.f_2.clone();
t_64 = ((x_63) ^ (1u8));
if (t_64) != 0 {
t_65 = k_strata_kernel_ledger_no_account_9eef99d8(0u8);
r_77 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(t_65)) };
} else {
t_66 = v_1.f_0.clone();
t_67 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(a1)) };
t_68 = k_strata_kernel_ledger_account_id_baae09fe_u(t_66, t_67, a2.clone(), a3.clone());
t_69 = Tstrata_types_LedgerAmount { f_0: x_61 };
{ let __nm_s = x_62;
match &*__nm_s.v {
__nm_Tstd_Option_75a97625::C0 => {
r_71 = 0u64;
}
__nm_Tstd_Option_75a97625::C1(__f0) => {
v_70 = __f0.clone();
r_71 = v_70.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
t_72 = __nm_seq(&*(a3.clone()), &*(Arc::<str>::from("")));
t_73 = ((t_72) ^ (1u8));
if (t_73) != 0 {
t_74 = k_strata_kernel_ledger_scope_value_6b18bec3(a3);
r_75 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(t_74)) };
} else {
r_75 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) };
}
t_76 = Tstrata_types_LedgerBalance { f_0: t_68, f_1: a2, f_2: t_69, f_3: r_71, f_4: r_75 };
r_77 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C0(t_76)) };
}
r_79 = r_77;
}
__nm_Tstrata_types_Result_8d16c8ab::C1(__f0) => {
v_78 = __f0.clone();
r_79 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_78)) };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
r_82 = r_80;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_81 = __f0.clone();
r_82 = Tstrata_types_Result_18778fd6 { v: Arc::new(__nm_Tstrata_types_Result_18778fd6::C1(v_81)) };
}
_ => {
__nm_trap();
}
}
}
return r_82;
}

pub fn k_strata_kernel_ledger_read_tree_balance_5274675e_u_l_50(mut a0: Tstrata_types_Check) -> u8 {
let mut t_51: Arc<str> = Arc::<str>::from("");
t_51 = a0.f_0.clone();
return __nm_seq(&*(t_51), &*(Arc::<str>::from("ledger:unknown-account")));
}

pub fn k_strata_kernel_ledger_refuse_d26f06c6_u(mut a0: Tstrata_types_ErrorKind, mut a1: Arc<str>, mut a2: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_intent_DomainError_new_996df661_u(a0, a2.clone());
t_1 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_2 = k_strata_kernel_intent_Check_fail_a37ca752_u(a1, a2);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.kernel.ledger.refuse", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_0, t_3);
}

pub fn k_strata_kernel_ledger_refused_831dfb7b_u(mut a0: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_ErrorKind, mut a2: Arc<str>, mut a3: Arc<str>) -> Tstrata_types_DomainError {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_3: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
t_0 = __nm_cat(&*(a2.clone()), &*(Arc::<str>::from(": ")));
t_1 = __nm_cat(&*(t_0), &*(a3.clone()));
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(a1, t_1);
t_3 = k_strata_kernel_intent_Check_fail_a37ca752_u(a2, a3);
t_4 = { let mut __t = a0; let __v = t_3; __nm_push("strata.kernel.ledger.refused", &mut __t, __v); __t };
return k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_2, t_4);
}

pub fn k_strata_kernel_ledger_replayed_balance_b0bc4d90(mut a0: Arc<Vec<Tstrata_types_LedgerEntry>>) -> Tstrata_types_Result_937e7a6c {
let mut t_0: Tstrata_types_Result_937e7a6c = Tstrata_types_Result_937e7a6c::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Tstd_Tuple2_7527028a = Tstd_Tuple2_7527028a::__nm_zero();
let mut t_3: Tstd_Tuple2_7527028a = Tstd_Tuple2_7527028a::__nm_zero();
let mut t_4: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_Result_937e7a6c = Tstrata_types_Result_937e7a6c::__nm_zero();
let mut v_9: i64 = 0i64;
let mut t_10: u64 = 0u64;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut x_15: u8 = 0u8;
let mut t_16: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut x_17: i64 = 0i64;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut x_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u64 = 0u64;
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u64 = 0u64;
let mut t_36: i64 = 0i64;
let mut r_37: Tstrata_types_Result_937e7a6c = Tstrata_types_Result_937e7a6c::__nm_zero();
let mut r_38: Tstrata_types_Result_937e7a6c = Tstrata_types_Result_937e7a6c::__nm_zero();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut v_42: u64 = 0u64;
let mut r_43: Tstd_Tuple2_7527028a = Tstd_Tuple2_7527028a::__nm_zero();
t_0 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C0((0u64 as i64))) };
t_1 = Big::S(0i64);
t_2 = Tstd_Tuple2_7527028a { f_0: t_0, f_1: t_1 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.ledger.replayed_balance");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a0[__nm_ix(t_5)].clone();
t_8 = t_3.f_0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_937e7a6c::C0(__f0) => {
v_9 = __f0.clone();
t_10 = t_4.f_1.clone();
t_11 = t_3.f_1.clone();
t_12 = Big::S(1i64);
t_13 = __nm_badd(t_11, t_12);
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_14 = ((__nm_btos(t_13)) as u64);
x_15 = (((t_10) == (t_14)) as u8);
t_16 = t_4.f_2.clone();
x_17 = t_16.f_0.clone();
t_18 = __nm_bofs(((v_9) as i128));
t_19 = __nm_bofs(((x_17) as i128));
x_20 = __nm_badd(t_18, t_19);
t_21 = ((x_15) ^ (1u8));
if (t_21) != 0 {
t_22 = t_3.f_1.clone();
t_23 = Big::S(1i64);
t_24 = __nm_badd(t_22, t_23);
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_24.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_25 = ((__nm_btos(t_24)) as u64);
r_38 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C1(t_25)) };
} else {
t_26 = Big::S(9223372036854775807i64);
t_27 = __nm_blt(t_26, x_20.clone());
t_28 = __nm_blit("9223372036854775808");
t_29 = __nm_bneg(t_28);
t_30 = __nm_blt(x_20.clone(), t_29);
t_31 = ((t_27) | (t_30));
if (t_31) != 0 {
t_32 = t_3.f_1.clone();
t_33 = Big::S(1i64);
t_34 = __nm_badd(t_32, t_33);
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_34.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_35 = ((__nm_btos(t_34)) as u64);
r_37 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C1(t_35)) };
} else {
if (((__nm_blt(x_20.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_20.clone())))) != 0 {
__nm_fail("strata.kernel.ledger.replayed_balance", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_36 = ((__nm_btos(x_20)) as i64);
r_37 = Tstrata_types_Result_937e7a6c { v: Arc::new(__nm_Tstrata_types_Result_937e7a6c::C0(t_36)) };
}
r_38 = r_37;
}
t_39 = t_3.f_1.clone();
t_40 = Big::S(1i64);
t_41 = __nm_badd(t_39, t_40);
r_43 = Tstd_Tuple2_7527028a { f_0: r_38, f_1: t_41 };
}
__nm_Tstrata_types_Result_937e7a6c::C1(__f0) => {
v_42 = __f0.clone();
r_43 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_43;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3.f_0.clone();
}

pub fn k_strata_kernel_ledger_require_9c7d9cc1_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_LedgerNeed) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_1: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_4: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_5: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(a1.clone())) };
t_2 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_0, t_1);
if (t_2) != 0 {
r_5 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
t_3 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(a1)) };
t_4 = k_strata_kernel_rules_insufficient_f1fa08ec(t_3);
r_5 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_4)) };
}
return r_5;
}

pub fn k_strata_kernel_ledger_same_limit_6a2fc594_u(mut a0: Tstrata_types_LedgerLimit, mut a1: Tstrata_types_LedgerUnit, mut a2: Tstd_Option_fa0a2375, mut a3: Arc<str>) -> u8 {
let mut t_0: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>> = (Arc::new(|_p0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>);
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: u8 = 0u8;
let mut v_5: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut r_6: u8 = 0u8;
let mut t_7: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = k_strata_types_LedgerUnit_eq_f08e7539_u(t_0, a1);
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerOwner| -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8> { k_strata_types_LedgerOwner_eq_b29c5b6e(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerOwner) -> Arc<dyn Fn(Tstrata_types_LedgerOwner) -> u8>>) };
t_3 = a0.f_1.clone();
t_4 = k_std_Option_eq_d797406e_u(t_2, t_3, a2.clone());
{ let __nm_s = a2;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_6 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_5 = __f0.clone();
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_7 = a0.f_6.clone();
t_8 = k_strata_kernel_ledger_scope_text_dc8db58d(t_7);
t_9 = __nm_seq(&*(t_8), &*(a3));
t_10 = ((r_6) | (t_9));
t_11 = ((t_4) & (t_10));
return ((t_1) & (t_11));
}

pub fn k_strata_kernel_ledger_schema_change_needs_d698a0c7(mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_15: u8 = 0u8;
let mut v_16: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_17: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_19: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_21: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_22: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_23: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_24: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_25: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_26: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_27: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_28: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_29: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_30: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_31: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_32: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_33: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_34: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_35: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_36: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_37: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_38: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_43: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_44: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_45: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_46: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_47: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_48: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_49: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut t_50: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_51: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_52: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_53: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_54: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_56: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut t_57: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_58: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_59: Tstrata_types_LedgerPoolName = Tstrata_types_LedgerPoolName::__nm_zero();
let mut t_60: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_61: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_62: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_63: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut v_64: Tstd_Option_19a690c6 = Tstd_Option_19a690c6::__nm_zero();
let mut v_65: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut t_68: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_69: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_70: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_71: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_73: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_76: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_77: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_82: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_85: u8 = 0u8;
let mut v_86: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_87: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_88: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_89: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_90: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_91: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_92: Arc<str> = Arc::<str>::from("");
let mut v_93: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_94: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_103: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_104: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_105: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_107: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_108: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_109: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_111: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_112: Arc<str> = Arc::<str>::from("");
let mut v_113: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_114: Arc<str> = Arc::<str>::from("");
let mut v_115: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_116: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_117: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_118: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_119: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.ledger.schema_change_needs");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
v_12 = __f2.clone();
v_13 = __f3.clone();
v_14 = __f4.clone();
v_15 = __f5.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_18 = __f0.clone();
v_19 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_22 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_25 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_26 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_27 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_28 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_29 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_30 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_31 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_32 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_33 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_34 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_35 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_36 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_37 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_38 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_43 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_44 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_45 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_46 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_47 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_48 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_49 = __f0.clone();
t_50 = v_49.f_1.clone();
{ let __nm_s = t_50;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_54 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_51 = __f0.clone();
t_52 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C7) };
t_53 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_52)) };
r_54 = { let mut __t = t_1; let __v = t_53; __nm_push("strata.kernel.ledger.schema_change_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_54;
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_55 = __f0.clone();
{ let __nm_s = v_55;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
v_56 = __f0.clone();
t_57 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C4(v_56)) };
t_58 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_57)) };
r_71 = { let mut __t = t_1; let __v = t_58; __nm_push("strata.kernel.ledger.schema_change_needs", &mut __t, __v); __t };
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
v_59 = __f0.clone();
t_60 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C5(v_59)) };
t_61 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_60)) };
r_71 = { let mut __t = t_1; let __v = t_61; __nm_push("strata.kernel.ledger.schema_change_needs", &mut __t, __v); __t };
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
{ let __nm_s = v_63;
match &*__nm_s.v {
__nm_Tstd_Option_fa0a2375::C0 => {
r_70 = t_1;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
v_65 = __f0.clone();
t_66 = k_strata_kernel_ledger_scope_text_dc8db58d(v_64);
t_67 = k_strata_kernel_ledger_scope_value_6b18bec3(t_66);
t_68 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C6(v_65, v_62, t_67)) };
t_69 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_68)) };
r_70 = { let mut __t = t_1; let __v = t_69; __nm_push("strata.kernel.ledger.schema_change_needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
r_119 = r_71;
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_72 = __f0.clone();
v_73 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_74 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_75 = __f0.clone();
v_76 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_77 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_78 = __f0.clone();
v_79 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_80 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_83 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_86 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_87 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_88 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_89 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_90 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_91 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_92 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_93 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_94 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_97 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_98 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_102 = __f0.clone();
v_103 = __f1.clone();
v_104 = __f2.clone();
v_105 = __f3.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
v_108 = __f2.clone();
v_109 = __f3.clone();
v_110 = __f4.clone();
v_111 = __f5.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_112 = __f0.clone();
v_113 = __f1.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_114 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_115 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_116 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_117 = __f0.clone();
r_119 = t_1;
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_118 = __f0.clone();
r_119 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_119;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_ledger_scope_text_dc8db58d(mut a0: Tstd_Option_19a690c6) -> Arc<str> {
let mut v_0: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_1: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_19a690c6::C0 => {
r_1 = Arc::<str>::from("");
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
v_0 = __f0.clone();
r_1 = v_0.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_kernel_ledger_scope_value_6b18bec3(mut a0: Arc<str>) -> Tstrata_types_LedgerScope {
return Tstrata_types_LedgerScope { f_0: a0 };
}

pub fn k_strata_kernel_ledger_tenant_of_e123cb7c_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_11ae3666 {
let mut t_0: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_1: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_6: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_10: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_11: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_16: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut r_17: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut r_18: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = a1.f_0.clone();
t_2 = k_strata_types_TenantId_eq_dc38ce95_u(t_0, t_1);
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_5 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_4, Arc::<str>::from("tenant:snapshot_matches_context"), Arc::<str>::from("snapshot holds another tenant"));
r_18 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_5)) };
} else {
t_6 = a0.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_8 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_7, Arc::<str>::from("tenant:exists"), Arc::<str>::from("no such tenant"));
r_17 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_0.clone();
t_11 = a1.f_0.clone();
t_12 = k_strata_types_TenantId_eq_dc38ce95_u(t_10, t_11);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
t_14 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_15 = k_strata_kernel_ledger_refuse_d26f06c6_u(t_14, Arc::<str>::from("tenant:snapshot_matches_context"), Arc::<str>::from("snapshot holds another tenant"));
r_16 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C1(t_15)) };
} else {
r_16 = Tstrata_types_Result_11ae3666 { v: Arc::new(__nm_Tstrata_types_Result_11ae3666::C0(v_9)) };
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
r_18 = r_17;
}
return r_18;
}

pub fn k_strata_kernel_ledger_tidy_0aa49ba2(mut a0: Tstrata_types_TenantSchema) -> Tstrata_types_TenantSchema {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Tstd_Map_19741f96 = Tstd_Map_19741f96::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut r_16: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = v_1.f_0.clone();
t_3 = k_std_map_size_8631b0f4(t_2);
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
t_6 = v_1.f_1.clone();
t_7 = k_std_map_size_25989d45(t_6);
t_8 = Big::S(0i64);
t_9 = __nm_beq(t_7, t_8);
t_10 = v_1.f_2.clone();
t_11 = __nm_bofu((((t_10.len() as u64)) as u128));
t_12 = Big::S(0i64);
t_13 = __nm_beq(t_11, t_12);
t_14 = ((t_9) & (t_13));
r_15 = ((t_5) & (t_14));
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
r_16 = Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) };
} else {
r_16 = a0.f_15.clone();
}
return Tstrata_types_TenantSchema { f_15: r_16, ..a0 };
}

pub fn k_strata_kernel_ledger_tidy_state_f7aadfe2(mut a0: Tstd_Option_7f437f1b) -> Tstd_Option_7f437f1b {
let mut v_0: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_1: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut r_6: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut r_7: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut x_8: Tstd_Option_e6c55bcd = Tstd_Option_e6c55bcd::__nm_zero();
let mut t_9: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut v_18: Arc<Vec<Tstrata_types_LedgerLimit>> = Arc::new(Vec::new());
let mut r_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Tstd_Map_6a04d885 = Tstd_Map_6a04d885::__nm_zero();
let mut t_22: Tstd_Map_928d38c4 = Tstd_Map_928d38c4::__nm_zero();
let mut t_23: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut r_24: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut r_25: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_25 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_0 = __f0.clone();
t_1 = v_0.f_2.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_7 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_2 = __f0.clone();
t_3 = __nm_bofu((((v_2.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
r_6 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C0) };
} else {
r_6 = Tstd_Option_e6c55bcd { v: Arc::new(__nm_Tstd_Option_e6c55bcd::C1(v_2)) };
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = v_0.f_0.clone();
t_10 = k_std_map_size_663f8673(t_9);
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
t_13 = v_0.f_1.clone();
t_14 = k_std_map_size_6aef7dee(t_13);
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
t_17 = ((t_12) & (t_16));
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e6c55bcd::C0 => {
r_19 = 1u8;
}
__nm_Tstd_Option_e6c55bcd::C1(__f0) => {
v_18 = __f0.clone();
r_19 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_20 = ((t_17) & (r_19));
if (t_20) != 0 {
r_24 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
} else {
t_21 = v_0.f_0.clone();
t_22 = v_0.f_1.clone();
t_23 = Tstrata_types_LedgerState { f_0: t_21, f_1: t_22, f_2: x_8 };
r_24 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C1(t_23)) };
}
r_25 = r_24;
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_0(mut cp_22: Tstrata_types_TenantState, mut a0: Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_1(mut cp_20: Tstrata_types_TenantState, mut cp_21: Tstrata_types_LedgerPoolName, mut a0: Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_20; let __c1 = cp_21; let __c2 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_ledger_tree_needs_288dc18c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_5: Tstrata_types_LedgerPoolName, mut cp_14: Tstrata_types_LedgerUnit, mut a0: Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_6: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_15: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>);
let mut t_16: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
t_4 = cp_3.f_5.clone();
t_6 = k_strata_kernel_ledger_pool_tree_a1314f42_u(t_4, cp_5);
t_15 = { let __c0 = cp_3.f_0.clone(); let __c1 = cp_14; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { k_strata_kernel_ledger_tree_needs_288dc18c_l_7(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>) };
t_16 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_17 = 0u64;
t_18 = (t_6.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.ledger.tree_needs");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
{ let __v = (&*(t_15.clone()))(t_6[__nm_ix(t_17)].clone()); __nm_push("strata.kernel.ledger.tree_needs", &mut t_16, __v); }
t_17 = (t_17).wrapping_add(1u64);
}
return t_16;
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_l_7(mut cp_8: Tstrata_types_TenantId, mut cp_10: Tstrata_types_LedgerUnit, mut cp_11: Arc<str>, mut a0: Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed {
let mut t_9: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_12: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_13: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
t_9 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(a0)) };
t_12 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_8, t_9, cp_10, cp_11);
t_13 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_12)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_13)) };
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_LedgerPoolName, mut a2: Tstrata_types_LedgerUnit, mut a3: Arc<str>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_LedgerPoolName>> = Arc::new(Vec::new());
let mut t_9: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed> = (Arc::new(|_p0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>);
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
t_0 = a0.f_5.clone();
t_1 = k_strata_kernel_ledger_pool_tree_a1314f42_u(t_0, a1);
t_9 = { let __c0 = a0.f_0.clone(); let __c1 = a2; let __c2 = a3; (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Tstrata_types_StateNeed { k_strata_kernel_ledger_tree_needs_288dc18c_u_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed>) };
t_10 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_11 = 0u64;
t_12 = (t_1.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.ledger.tree_needs");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_1[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.ledger.tree_needs", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_ledger_tree_needs_288dc18c_u_l_2(mut cp_3: Tstrata_types_TenantId, mut cp_5: Tstrata_types_LedgerUnit, mut cp_6: Arc<str>, mut a0: Tstrata_types_LedgerPoolName) -> Tstrata_types_StateNeed {
let mut t_4: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut t_7: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_8: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
t_4 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(a0)) };
t_7 = k_strata_kernel_ledger_account_id_baae09fe_u(cp_3, t_4, cp_5, cp_6);
t_8 = Tstrata_types_LedgerNeed { v: Arc::new(__nm_Tstrata_types_LedgerNeed::C0(t_7)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C5(t_8)) };
}

pub fn k_strata_kernel_ledger_unit_declared_32f837ff_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_LedgerUnit) -> u8 {
let mut t_0: Tstd_Option_65b8b3a0 = Tstd_Option_65b8b3a0::__nm_zero();
let mut v_1: Tstrata_types_LedgerDeclarations = Tstrata_types_LedgerDeclarations::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_918c0c4a = Tstd_Map_918c0c4a::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = a0.f_15.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_3 = v_1.f_0.clone();
r_4 = k_std_map_has_cccebae6_u(t_2, t_3, a1);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_kernel_ledger_unknown_unit_43b9c2e9(mut a0: Tstrata_types_LedgerUnit) -> Tstrata_types_DomainError {
let mut t_0: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
t_0 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_1 = a0.f_0.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("the tenant declares no ledger unit ")), &*(t_1));
return k_strata_kernel_ledger_refuse_d26f06c6_u(t_0, Arc::<str>::from("ledger:unknown-unit"), t_2);
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_bf6b37d9 { k_strata_kernel_ledger_verify_access_1f2060d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9>) };
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut t_2: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_6: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_7: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_16: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_17: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_18: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_28: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_2 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(cp_1, a0.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_3 = __f0.clone();
t_4 = a0.f_1.clone();
t_5 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_6 = k_strata_kernel_ledger_may_read_98ad4855_u(v_3.clone(), t_4, t_5);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_7 = __f0.clone();
{ let __nm_s = v_7;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
t_8 = a0.f_1.clone();
t_9 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_10 = k_strata_kernel_ledger_holds_d112e576_u(v_3, t_8, t_9);
if (t_10) != 0 {
r_17 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_12 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_13 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read"), f_1: 0u8, f_2: Arc::<str>::from("does not hold ledger-read without a ledger policy") };
t_14 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_15 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_16 = Tstrata_types_DomainError { f_0: t_11, f_1: Arc::<str>::from("verifying a balance needs ledger-read, unbounded by a ledger policy"), f_2: t_14, f_3: t_15 };
r_17 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_16)) };
}
r_24 = r_17;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
t_18 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_19 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_20 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read"), f_1: 0u8, f_2: Arc::<str>::from("does not hold ledger-read without a ledger policy") };
t_21 = { let mut __t = t_19; let __v = t_20; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_22 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_23 = Tstrata_types_DomainError { f_0: t_18, f_1: Arc::<str>::from("verifying a balance needs ledger-read, unbounded by a ledger policy"), f_2: t_21, f_3: t_22 };
r_24 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_25 = __f0.clone();
r_26 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
r_28 = r_26;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_27 = __f0.clone();
r_28 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_ledger_verify_access_1f2060d4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Context) -> Tstrata_types_Result_bf6b37d9 {
let mut t_0: Tstrata_types_Result_11ae3666 = Tstrata_types_Result_11ae3666::__nm_zero();
let mut v_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Tstd_Option_fa0a2375 = Tstd_Option_fa0a2375::__nm_zero();
let mut t_4: Tstrata_types_Result_691c0f6f = Tstrata_types_Result_691c0f6f::__nm_zero();
let mut v_5: Tstrata_kernel_ledger_Reach = Tstrata_kernel_ledger_Reach::__nm_zero();
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_13: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_15: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_16: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_20: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_22: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
t_0 = k_strata_kernel_ledger_tenant_of_e123cb7c_u(a0, a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_11ae3666::C0(__f0) => {
v_1 = __f0.clone();
t_2 = a1.f_1.clone();
t_3 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) };
t_4 = k_strata_kernel_ledger_may_read_98ad4855_u(v_1.clone(), t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_691c0f6f::C0(__f0) => {
v_5 = __f0.clone();
{ let __nm_s = v_5;
match &*__nm_s.v {
__nm_Tstrata_kernel_ledger_Reach::C0 => {
t_6 = a1.f_1.clone();
t_7 = k_strata_kernel_ledger_LEDGER_READ_1cd50b6b(0u8);
t_8 = k_strata_kernel_ledger_holds_d112e576_u(v_1, t_6, t_7);
if (t_8) != 0 {
r_15 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
} else {
t_9 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_10 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_11 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read"), f_1: 0u8, f_2: Arc::<str>::from("does not hold ledger-read without a ledger policy") };
t_12 = { let mut __t = t_10; let __v = t_11; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_13 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_14 = Tstrata_types_DomainError { f_0: t_9, f_1: Arc::<str>::from("verifying a balance needs ledger-read, unbounded by a ledger policy"), f_2: t_12, f_3: t_13 };
r_15 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_14)) };
}
r_22 = r_15;
}
__nm_Tstrata_kernel_ledger_Reach::C1 => {
t_16 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_17 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_18 = Tstrata_types_Check { f_0: Arc::<str>::from("permission:capability:ledger-read"), f_1: 0u8, f_2: Arc::<str>::from("does not hold ledger-read without a ledger policy") };
t_19 = { let mut __t = t_17; let __v = t_18; __nm_push("strata.kernel.ledger.verify_access", &mut __t, __v); __t };
t_20 = Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) };
t_21 = Tstrata_types_DomainError { f_0: t_16, f_1: Arc::<str>::from("verifying a balance needs ledger-read, unbounded by a ledger policy"), f_2: t_19, f_3: t_20 };
r_22 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_22;
}
__nm_Tstrata_types_Result_691c0f6f::C1(__f0) => {
v_23 = __f0.clone();
r_24 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_11ae3666::C1(__f0) => {
v_25 = __f0.clone();
r_26 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

