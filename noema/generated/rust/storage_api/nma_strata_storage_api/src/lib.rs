#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_char::*;
use nma_std_cmp::*;
use nma_std_crypto::*;
use nma_std_eq::*;
use nma_std_int::*;
use nma_std_set::*;
use nma_std_str_cyc_1::*;
use nma_std_str_cyc_2::*;
use nma_std_str_cyc_3::*;
use nma_std_str_cyc_4::*;
use nma_std_utf8::*;
use nma_strata_kernel_automation::*;
use nma_strata_kernel_canon::*;
use nma_strata_kernel_debug::*;
use nma_strata_kernel_expr_cyc::*;
use nma_strata_kernel_intent::*;
use nma_strata_kernel_json::*;
use nma_strata_kernel_limits::*;
use nma_strata_kernel_model::*;
use nma_strata_kernel_model_core::*;
use nma_strata_kernel_query_plan_cyc::*;
use nma_strata_kernel_schema::*;
use nma_strata_kernel_scoped::*;
use nma_strata_kernel_state::*;
use nma_strata_kernel_types::*;
use nma_strata_types::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_05a0cbd6 {
C0,
C1(Tstrata_storage_api_jobs_JobState),
}
#[derive(Clone)]
pub struct Tstd_Option_05a0cbd6 { pub v: Arc<__nm_Tstd_Option_05a0cbd6> }

impl Tstd_Option_05a0cbd6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_1758e262 {
C0,
C1(Tstrata_storage_api_jobs_ExceptionKind),
}
#[derive(Clone)]
pub struct Tstd_Option_1758e262 { pub v: Arc<__nm_Tstd_Option_1758e262> }

impl Tstd_Option_1758e262 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_4d7b0abf {
C0,
C1(Tstrata_storage_api_audit_chain_AuditAnchor),
}
#[derive(Clone)]
pub struct Tstd_Option_4d7b0abf { pub v: Arc<__nm_Tstd_Option_4d7b0abf> }

impl Tstd_Option_4d7b0abf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_4d7b0abf { v: Arc::new(__nm_Tstd_Option_4d7b0abf::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_5a6bc32e {
C0,
C1(Tstrata_storage_api_sealed_Token),
}
#[derive(Clone)]
pub struct Tstd_Option_5a6bc32e { pub v: Arc<__nm_Tstd_Option_5a6bc32e> }

impl Tstd_Option_5a6bc32e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_989b34ae {
C0,
C1(Tstrata_storage_api_audit_chain_ChainedAuditEntry),
}
#[derive(Clone)]
pub struct Tstd_Option_989b34ae { pub v: Arc<__nm_Tstd_Option_989b34ae> }

impl Tstd_Option_989b34ae {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_989b34ae { v: Arc::new(__nm_Tstd_Option_989b34ae::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_ae842b6e {
C0,
C1(Tstrata_storage_api_jobs_RunState),
}
#[derive(Clone)]
pub struct Tstd_Option_ae842b6e { pub v: Arc<__nm_Tstd_Option_ae842b6e> }

impl Tstd_Option_ae842b6e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_e0e5a386 {
C0,
C1(Tstrata_storage_api_generation_Generation),
}
#[derive(Clone)]
pub struct Tstd_Option_e0e5a386 { pub v: Arc<__nm_Tstd_Option_e0e5a386> }

impl Tstd_Option_e0e5a386 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_e0e5a386 { v: Arc::new(__nm_Tstd_Option_e0e5a386::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_14e28803 {
pub f_0: Tstrata_storage_api_audit_chain_AuditChainReport,
pub f_1: Tstd_Option_f6b598a7,
}

impl Tstd_Tuple2_14e28803 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_14e28803 { f_0: Tstrata_storage_api_audit_chain_AuditChainReport { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) }, f_4: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_5: 0u8 }, f_1: Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_AuditEntry {
pub f_0: i64,
pub f_1: Arc<str>,
pub f_2: Arc<str>,
pub f_3: Arc<str>,
pub f_4: Arc<str>,
}

impl Tstrata_storage_api_AuditEntry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_AuditEntry { f_0: 0i64, f_1: Arc::<str>::from(""), f_2: Arc::<str>::from(""), f_3: Arc::<str>::from(""), f_4: Arc::<str>::from("") } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_ExecuteError {
C0(Tstrata_types_DomainError),
C1(Tstrata_storage_api_StoreError),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_ExecuteError { pub v: Arc<__nm_Tstrata_storage_api_ExecuteError> }

impl Tstrata_storage_api_ExecuteError {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_ExecuteError { v: Arc::new(__nm_Tstrata_storage_api_ExecuteError::C0(Tstrata_types_DomainError { f_0: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) }, f_1: Arc::<str>::from(""), f_2: Arc::new(Vec::new()), f_3: Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) } })) } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_PrincipalRemoval {
pub f_0: u64,
pub f_1: u64,
pub f_2: u64,
pub f_3: u64,
pub f_4: u64,
pub f_5: u64,
pub f_6: u64,
pub f_7: u64,
pub f_8: u64,
pub f_9: u64,
}

impl Tstrata_storage_api_PrincipalRemoval {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_PrincipalRemoval { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: 0u64, f_4: 0u64, f_5: 0u64, f_6: 0u64, f_7: 0u64, f_8: 0u64, f_9: 0u64 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_StoreError {
C0(Tstd_Option_41bef1c5, Tstd_Option_41bef1c5, Tstd_Option_e0e5a386),
C1(Arc<str>),
C2(Arc<str>),
C3(Arc<str>),
C4(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_StoreError { pub v: Arc<__nm_Tstrata_storage_api_StoreError> }

impl Tstrata_storage_api_StoreError {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_StoreError { v: Arc::new(__nm_Tstrata_storage_api_StoreError::C0(Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, Tstd_Option_e0e5a386 { v: Arc::new(__nm_Tstd_Option_e0e5a386::C0) })) } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_audit_chain_AuditAnchor {
pub f_0: u64,
pub f_1: Arc<str>,
pub f_2: i64,
}

impl Tstrata_storage_api_audit_chain_AuditAnchor {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_audit_chain_AuditAnchor { f_0: 0u64, f_1: Arc::<str>::from(""), f_2: 0i64 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_audit_chain_AuditChainReport {
pub f_0: u64,
pub f_1: u64,
pub f_2: u64,
pub f_3: Tstd_Option_f6b598a7,
pub f_4: Tstd_Option_ac72a09a,
pub f_5: u8,
}

impl Tstrata_storage_api_audit_chain_AuditChainReport {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_audit_chain_AuditChainReport { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) }, f_4: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_5: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_audit_chain_ChainedAuditEntry {
pub f_0: u64,
pub f_1: Tstrata_storage_api_AuditEntry,
pub f_2: Tstd_Option_ac72a09a,
}

impl Tstrata_storage_api_audit_chain_ChainedAuditEntry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_audit_chain_ChainedAuditEntry { f_0: 0u64, f_1: Tstrata_storage_api_AuditEntry { f_0: 0i64, f_1: Arc::<str>::from(""), f_2: Arc::<str>::from(""), f_3: Arc::<str>::from(""), f_4: Arc::<str>::from("") }, f_2: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_generation_Generation {
pub f_0: u128,
pub f_1: u64,
}

impl Tstrata_storage_api_generation_Generation {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_generation_Generation { f_0: 0u128, f_1: 0u64 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_jobs_ExceptionKind {
C0,
C1,
C2,
C3,
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_ExceptionKind { pub v: Arc<__nm_Tstrata_storage_api_jobs_ExceptionKind> }

impl Tstrata_storage_api_jobs_ExceptionKind {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_jobs_JobState {
C0,
C1,
C2,
C3,
C4,
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_JobState { pub v: Arc<__nm_Tstrata_storage_api_jobs_JobState> }

impl Tstrata_storage_api_jobs_JobState {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_jobs_RunState {
C0,
C1,
C2,
C3,
C4,
C5,
C6,
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_RunState { pub v: Arc<__nm_Tstrata_storage_api_jobs_RunState> }

impl Tstrata_storage_api_jobs_RunState {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_resident_HeldHeader {
pub f_0: Tstrata_storage_api_generation_Generation,
pub f_1: Arc<str>,
pub f_2: Tstrata_types_TenantSchema,
pub f_3: Tstd_Map_b4c7e4e8,
pub f_4: Tstd_Option_f1560149,
}

impl Tstrata_storage_api_resident_HeldHeader {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_resident_HeldHeader { f_0: Tstrata_storage_api_generation_Generation { f_0: 0u128, f_1: 0u64 }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_3: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_sealed_Token {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Arc<str>,
}

impl Tstrata_storage_api_sealed_Token {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_sealed_Token { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Arc::<str>::from("") } }
}

pub fn k_strata_storage_api_PrincipalRemoval_is_e_456cc326(mut a0: Tstrata_storage_api_PrincipalRemoval) -> u8 {
let mut t_0: u64 = 0u64;
let mut t_1: u8 = 0u8;
let mut t_2: u64 = 0u64;
let mut t_3: u8 = 0u8;
let mut t_4: u64 = 0u64;
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: u64 = 0u64;
let mut t_13: u8 = 0u8;
let mut t_14: u64 = 0u64;
let mut t_15: u8 = 0u8;
let mut t_16: u64 = 0u64;
let mut t_17: u8 = 0u8;
let mut t_18: u64 = 0u64;
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = (((t_0) == (0u64)) as u8);
t_2 = a0.f_1.clone();
t_3 = (((t_2) == (0u64)) as u8);
t_4 = a0.f_2.clone();
t_5 = (((t_4) == (0u64)) as u8);
t_6 = a0.f_3.clone();
t_7 = (((t_6) == (0u64)) as u8);
t_8 = a0.f_4.clone();
t_9 = (((t_8) == (0u64)) as u8);
t_10 = a0.f_5.clone();
t_11 = (((t_10) == (0u64)) as u8);
t_12 = a0.f_6.clone();
t_13 = (((t_12) == (0u64)) as u8);
t_14 = a0.f_7.clone();
t_15 = (((t_14) == (0u64)) as u8);
t_16 = a0.f_8.clone();
t_17 = (((t_16) == (0u64)) as u8);
t_18 = a0.f_9.clone();
t_19 = (((t_18) == (0u64)) as u8);
t_20 = ((t_17) & (t_19));
t_21 = ((t_15) & (t_20));
t_22 = ((t_13) & (t_21));
t_23 = ((t_11) & (t_22));
t_24 = ((t_9) & (t_23));
t_25 = ((t_7) & (t_24));
t_26 = ((t_5) & (t_25));
t_27 = ((t_3) & (t_26));
return ((t_1) & (t_27));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>, mut a1: Tstrata_storage_api_audit_chain_AuditAnchor) -> Tstd_Option_f6b598a7 {
let mut t_0: u64 = 0u64;
let mut t_1: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut r_9: u64 = 0u64;
let mut r_10: u64 = 0u64;
let mut x_11: u64 = 0u64;
let mut t_12: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut t_13: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut t_14: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_20: u8 = 0u8;
let mut r_21: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut v_22: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut r_23: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut x_24: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u8 = 0u8;
let mut t_27: u64 = 0u64;
let mut t_28: Big = Big::default();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: u64 = 0u64;
let mut t_31: Big = Big::default();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: u64 = 0u64;
let mut t_34: Big = Big::default();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: u64 = 0u64;
let mut t_37: Big = Big::default();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut t_50: Big = Big::default();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut v_55: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut t_56: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_59: Big = Big::default();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: u8 = 0u8;
let mut t_67: u64 = 0u64;
let mut t_68: u64 = 0u64;
let mut t_69: Big = Big::default();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_74: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_75: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_76: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_77: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
t_0 = 0u64;
t_2 = 0u64;
t_3 = (a0.len() as u64);
'l_L_4: loop {
__nm_tick("strata.storage_api.audit_chain.anchor_break");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a0[__nm_ix(t_2)].clone();
t_5 = t_1.f_2.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_10 = t_0;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_6 = __f0.clone();
t_7 = t_1.f_0.clone();
t_8 = (((t_0) < (t_7)) as u8);
if (t_8) != 0 {
r_9 = t_1.f_0.clone();
} else {
r_9 = t_0;
}
r_10 = r_9;
}
_ => {
__nm_trap();
}
}
}
t_0 = r_10;
t_2 = (t_2).wrapping_add(1u64);
}
x_11 = t_0;
t_12 = Tstd_Option_989b34ae { v: Arc::new(__nm_Tstd_Option_989b34ae::C0) };
t_13 = t_12;
t_15 = 0u64;
t_16 = (a0.len() as u64);
'l_L_17: loop {
__nm_tick("strata.storage_api.audit_chain.anchor_break");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = a0[__nm_ix(t_15)].clone();
{ let __nm_s = t_13.clone();
match &*__nm_s.v {
__nm_Tstd_Option_989b34ae::C0 => {
t_18 = t_14.f_0.clone();
t_19 = a1.f_0.clone();
t_20 = (((t_18) == (t_19)) as u8);
if (t_20) != 0 {
r_21 = Tstd_Option_989b34ae { v: Arc::new(__nm_Tstd_Option_989b34ae::C1(t_14)) };
} else {
r_21 = Tstd_Option_989b34ae { v: Arc::new(__nm_Tstd_Option_989b34ae::C0) };
}
r_23 = r_21;
}
__nm_Tstd_Option_989b34ae::C1(__f0) => {
v_22 = __f0.clone();
r_23 = t_13;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_23;
t_15 = (t_15).wrapping_add(1u64);
}
x_24 = t_13;
t_25 = a1.f_0.clone();
t_26 = (((x_11) < (t_25)) as u8);
if (t_26) != 0 {
t_27 = (x_11).wrapping_add(1u64);
if ((((t_27) < (x_11)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.anchor_break", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_28 = __nm_bofu(((x_11) as u128));
t_29 = __nm_bdec(t_28);
t_30 = a1.f_0.clone();
t_31 = __nm_bofu(((t_30) as u128));
t_32 = __nm_bdec(t_31);
t_33 = (x_11).wrapping_add(1u64);
if ((((t_33) < (x_11)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.anchor_break", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_34 = __nm_bofu(((t_33) as u128));
t_35 = __nm_bdec(t_34);
t_36 = a1.f_0.clone();
t_37 = __nm_bofu(((t_36) as u128));
t_38 = __nm_bdec(t_37);
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(" are lost")));
t_40 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_39));
t_41 = __nm_cat(&*(t_35), &*(t_40));
t_42 = __nm_cat(&*(Arc::<str>::from("; lines ")), &*(t_41));
t_43 = __nm_cat(&*(t_32), &*(t_42));
t_44 = __nm_cat(&*(Arc::<str>::from(", behind the anchored head at line ")), &*(t_43));
t_45 = __nm_cat(&*(t_29), &*(t_44));
t_46 = __nm_cat(&*(Arc::<str>::from("AnchorMismatch: the chain ends at line ")), &*(t_45));
t_47 = Tstd_Tuple2_c305c835 { f_0: t_27, f_1: t_46 };
r_77 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_47)) };
} else {
{ let __nm_s = x_24;
match &*__nm_s.v {
__nm_Tstd_Option_989b34ae::C0 => {
t_48 = a1.f_0.clone();
t_49 = a1.f_0.clone();
t_50 = __nm_bofu(((t_49) as u128));
t_51 = __nm_bdec(t_50);
t_52 = __nm_cat(&*(t_51), &*(Arc::<str>::from(" is not the line that was anchored")));
t_53 = __nm_cat(&*(Arc::<str>::from("AnchorMismatch: line ")), &*(t_52));
t_54 = Tstd_Tuple2_c305c835 { f_0: t_48, f_1: t_53 };
r_76 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_54)) };
}
__nm_Tstd_Option_989b34ae::C1(__f0) => {
v_55 = __f0.clone();
t_56 = v_55.f_2.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_57 = a1.f_0.clone();
t_58 = a1.f_0.clone();
t_59 = __nm_bofu(((t_58) as u128));
t_60 = __nm_bdec(t_59);
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" is not the line that was anchored")));
t_62 = __nm_cat(&*(Arc::<str>::from("AnchorMismatch: line ")), &*(t_61));
t_63 = Tstd_Tuple2_c305c835 { f_0: t_57, f_1: t_62 };
r_75 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_63)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_64 = __f0.clone();
t_65 = a1.f_1.clone();
t_66 = __nm_seq(&*(v_64), &*(t_65));
if (t_66) != 0 {
r_74 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
} else {
t_67 = a1.f_0.clone();
t_68 = a1.f_0.clone();
t_69 = __nm_bofu(((t_68) as u128));
t_70 = __nm_bdec(t_69);
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(" is not the line that was anchored")));
t_72 = __nm_cat(&*(Arc::<str>::from("AnchorMismatch: line ")), &*(t_71));
t_73 = Tstd_Tuple2_c305c835 { f_0: t_67, f_1: t_72 };
r_74 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_73)) };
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
r_77 = r_76;
}
return r_77;
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>) -> Arc<dyn Fn(Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_4d7b0abf| -> Tstrata_storage_api_audit_chain_AuditChainReport { k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport>) };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0(mut cp_1: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>, mut a0: Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport {
let mut t_2: Big = Big::default();
let mut t_3: u64 = 0u64;
let mut t_4: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_6: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_7: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_8: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut t_9: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut t_10: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_15: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_17: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_22: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_23: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_26: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_27: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_32: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_33: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_37: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_38: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_41: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_42: Big = Big::default();
let mut t_43: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_46: Big = Big::default();
let mut t_47: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_storage_api_AuditEntry = Tstrata_storage_api_AuditEntry::__nm_zero();
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut x_58: u8 = 0u8;
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_63: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_65: u8 = 0u8;
let mut t_66: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_67: u64 = 0u64;
let mut t_68: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_69: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_72: u64 = 0u64;
let mut t_73: u64 = 0u64;
let mut t_74: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_75: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_76: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_79: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_80: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_81: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_82: u64 = 0u64;
let mut t_83: u64 = 0u64;
let mut x_84: u64 = 0u64;
let mut t_85: u64 = 0u64;
let mut t_86: u8 = 0u8;
let mut x_87: u8 = 0u8;
let mut t_88: u64 = 0u64;
let mut t_89: u64 = 0u64;
let mut t_90: u64 = 0u64;
let mut t_91: u64 = 0u64;
let mut t_92: Big = Big::default();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: u64 = 0u64;
let mut t_95: u8 = 0u8;
let mut t_96: u64 = 0u64;
let mut r_97: u64 = 0u64;
let mut t_98: Big = Big::default();
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_105: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_106: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_107: u8 = 0u8;
let mut t_108: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_109: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_110: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_111: Big = Big::default();
let mut t_112: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_116: Big = Big::default();
let mut t_117: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_storage_api_AuditEntry = Tstrata_storage_api_AuditEntry::__nm_zero();
let mut t_120: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut x_128: u8 = 0u8;
let mut t_129: u64 = 0u64;
let mut t_130: u64 = 0u64;
let mut t_131: u64 = 0u64;
let mut t_132: u64 = 0u64;
let mut r_133: u64 = 0u64;
let mut t_134: u64 = 0u64;
let mut t_135: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_136: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_137: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_138: u8 = 0u8;
let mut t_139: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_140: u64 = 0u64;
let mut t_141: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_142: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_143: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut r_144: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut r_145: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_146: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_147: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut x_148: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut t_149: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut v_150: Tstrata_storage_api_audit_chain_AuditAnchor = Tstrata_storage_api_audit_chain_AuditAnchor::__nm_zero();
let mut r_151: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut x_152: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_153: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_154: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_155: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut x_156: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_157: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_158: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_159: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_160: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_161: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_162: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_163: u64 = 0u64;
let mut t_164: u64 = 0u64;
let mut t_165: u64 = 0u64;
let mut v_166: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_167: u8 = 0u8;
t_2 = __nm_bofu((((cp_1.len() as u64)) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_2.clone())))) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_3 = ((__nm_btos(t_2)) as u64);
t_4 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
t_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_6 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_3, f_1: 0u64, f_2: 0u64, f_3: t_4, f_4: t_5, f_5: 0u8 };
t_7 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
t_8 = Tstd_Tuple2_14e28803 { f_0: t_6, f_1: t_7 };
t_9 = t_8;
t_11 = 0u64;
t_12 = (cp_1.len() as u64);
'l_L_13: loop {
__nm_tick("strata.storage_api.audit_chain.verify_audit_chain");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = cp_1[__nm_ix(t_11)].clone();
t_14 = t_9.f_0.clone();
t_15 = t_14.f_3.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_16 = t_10.f_2.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_17 = t_9.f_1.clone();
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_18 = t_14.f_0.clone();
t_19 = t_14.f_1.clone();
t_20 = (t_19).wrapping_add(1u64);
if ((((t_20) < (t_19)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_21 = t_14.f_2.clone();
t_22 = t_14.f_3.clone();
t_23 = t_14.f_4.clone();
t_24 = t_14.f_5.clone();
t_25 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_18, f_1: t_20, f_2: t_21, f_3: t_22, f_4: t_23, f_5: t_24 };
t_26 = t_9.f_1.clone();
r_38 = Tstd_Tuple2_14e28803 { f_0: t_25, f_1: t_26 };
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_27 = __f0.clone();
t_28 = t_14.f_0.clone();
t_29 = t_14.f_1.clone();
t_30 = t_14.f_2.clone();
t_31 = t_10.f_0.clone();
t_32 = Tstd_Tuple2_c305c835 { f_0: t_31, f_1: Arc::<str>::from("a line without a chain value follows chained lines") };
t_33 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_32)) };
t_34 = t_14.f_4.clone();
t_35 = t_14.f_5.clone();
t_36 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_28, f_1: t_29, f_2: t_30, f_3: t_33, f_4: t_34, f_5: t_35 };
t_37 = t_9.f_1.clone();
r_38 = Tstd_Tuple2_14e28803 { f_0: t_36, f_1: t_37 };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_38;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_39 = __f0.clone();
t_40 = t_9.f_1.clone();
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_41 = Arc::new(Vec::<Big>::new());
t_42 = Big::S(0i64);
t_43 = { let mut __t = t_41; let __v = t_42; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
t_44 = k_std_unicode_encode_7dd1ca56(t_43);
t_45 = Arc::new(Vec::<Big>::new());
t_46 = Big::S(0i64);
t_47 = { let mut __t = t_45; let __v = t_46; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
t_48 = k_std_unicode_encode_7dd1ca56(t_47);
t_49 = t_10.f_1.clone();
t_50 = k_strata_storage_api_json_AuditEntry_7008a706(t_49);
t_51 = k_strata_kernel_canon_canonical_json_57023ca2(t_50);
t_52 = __nm_cat(&*(t_48), &*(t_51));
t_53 = __nm_cat(&*(Arc::<str>::from("")), &*(t_52));
t_54 = __nm_cat(&*(t_44), &*(t_53));
t_55 = __nm_cat(&*(Arc::<str>::from("strata/audit-chain/v1")), &*(t_54));
t_56 = k_std_str_bytes_33c0a508(t_55);
t_57 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_56);
x_58 = __nm_seq(&*(t_57), &*(v_39.clone()));
if (x_58) != 0 {
t_59 = t_14.f_0.clone();
t_60 = t_14.f_1.clone();
t_61 = t_14.f_2.clone();
t_62 = (t_61).wrapping_add(1u64);
if ((((t_62) < (t_61)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_63 = t_14.f_3.clone();
t_64 = t_14.f_4.clone();
t_65 = t_14.f_5.clone();
t_66 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_59, f_1: t_60, f_2: t_62, f_3: t_63, f_4: t_64, f_5: t_65 };
t_67 = t_10.f_0.clone();
t_68 = Tstd_Tuple2_c305c835 { f_0: t_67, f_1: v_39 };
t_69 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_68)) };
r_80 = Tstd_Tuple2_14e28803 { f_0: t_66, f_1: t_69 };
} else {
t_70 = t_14.f_0.clone();
t_71 = t_14.f_1.clone();
t_72 = t_14.f_2.clone();
t_73 = t_10.f_0.clone();
t_74 = Tstd_Tuple2_c305c835 { f_0: t_73, f_1: Arc::<str>::from("the line does not hash to its chain value: it, or the line before it, was altered or removed") };
t_75 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_74)) };
t_76 = t_14.f_4.clone();
t_77 = t_14.f_5.clone();
t_78 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_70, f_1: t_71, f_2: t_72, f_3: t_75, f_4: t_76, f_5: t_77 };
t_79 = t_9.f_1.clone();
r_80 = Tstd_Tuple2_14e28803 { f_0: t_78, f_1: t_79 };
}
r_144 = r_80;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_81 = __f0.clone();
t_82 = v_81.f_0.clone();
t_83 = (t_82).wrapping_add(1u64);
if ((((t_83) < (t_82)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 overflow")));
} else {
}
x_84 = t_83;
t_85 = t_10.f_0.clone();
t_86 = (((x_84) == (t_85)) as u8);
x_87 = ((t_86) ^ (1u8));
if (x_87) != 0 {
t_88 = t_14.f_0.clone();
t_89 = t_14.f_1.clone();
t_90 = t_14.f_2.clone();
t_91 = t_10.f_0.clone();
t_92 = __nm_bofu(((x_84) as u128));
t_93 = __nm_bdec(t_92);
t_94 = t_10.f_0.clone();
t_95 = (((0u64) < (t_94)) as u8);
if (t_95) != 0 {
t_96 = t_10.f_0.clone();
if ((((1u64) > (t_96)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 underflow")));
} else {
}
r_97 = (t_96).wrapping_sub(1u64);
} else {
r_97 = 0u64;
}
t_98 = __nm_bofu(((r_97) as u128));
t_99 = __nm_bdec(t_98);
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(" are missing")));
t_101 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_100));
t_102 = __nm_cat(&*(t_93), &*(t_101));
t_103 = __nm_cat(&*(Arc::<str>::from("lines ")), &*(t_102));
t_104 = Tstd_Tuple2_c305c835 { f_0: t_91, f_1: t_103 };
t_105 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_104)) };
t_106 = t_14.f_4.clone();
t_107 = t_14.f_5.clone();
t_108 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_88, f_1: t_89, f_2: t_90, f_3: t_105, f_4: t_106, f_5: t_107 };
t_109 = t_9.f_1.clone();
r_143 = Tstd_Tuple2_14e28803 { f_0: t_108, f_1: t_109 };
} else {
t_110 = Arc::new(Vec::<Big>::new());
t_111 = Big::S(0i64);
t_112 = { let mut __t = t_110; let __v = t_111; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
t_113 = k_std_unicode_encode_7dd1ca56(t_112);
t_114 = v_81.f_1.clone();
t_115 = Arc::new(Vec::<Big>::new());
t_116 = Big::S(0i64);
t_117 = { let mut __t = t_115; let __v = t_116; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
t_118 = k_std_unicode_encode_7dd1ca56(t_117);
t_119 = t_10.f_1.clone();
t_120 = k_strata_storage_api_json_AuditEntry_7008a706(t_119);
t_121 = k_strata_kernel_canon_canonical_json_57023ca2(t_120);
t_122 = __nm_cat(&*(t_118), &*(t_121));
t_123 = __nm_cat(&*(t_114), &*(t_122));
t_124 = __nm_cat(&*(t_113), &*(t_123));
t_125 = __nm_cat(&*(Arc::<str>::from("strata/audit-chain/v1")), &*(t_124));
t_126 = k_std_str_bytes_33c0a508(t_125);
t_127 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_126);
x_128 = __nm_seq(&*(t_127), &*(v_39.clone()));
t_129 = t_14.f_0.clone();
t_130 = t_14.f_1.clone();
if (x_128) != 0 {
t_131 = t_14.f_2.clone();
t_132 = (t_131).wrapping_add(1u64);
if ((((t_132) < (t_131)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 overflow")));
} else {
}
r_133 = t_132;
} else {
r_133 = t_14.f_2.clone();
}
if (x_128) != 0 {
r_136 = t_14.f_3.clone();
} else {
t_134 = t_10.f_0.clone();
t_135 = Tstd_Tuple2_c305c835 { f_0: t_134, f_1: Arc::<str>::from("the line does not hash to its chain value: it, or the line before it, was altered or removed") };
r_136 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_135)) };
}
t_137 = t_14.f_4.clone();
t_138 = t_14.f_5.clone();
t_139 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_129, f_1: t_130, f_2: r_133, f_3: r_136, f_4: t_137, f_5: t_138 };
if (x_128) != 0 {
t_140 = t_10.f_0.clone();
t_141 = Tstd_Tuple2_c305c835 { f_0: t_140, f_1: v_39 };
r_142 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_141)) };
} else {
r_142 = t_9.f_1.clone();
}
r_143 = Tstd_Tuple2_14e28803 { f_0: t_139, f_1: r_142 };
}
r_144 = r_143;
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
}
_ => {
__nm_trap();
}
}
}
r_147 = r_145;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_146 = __f0.clone();
r_147 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_147;
t_11 = (t_11).wrapping_add(1u64);
}
x_148 = t_9;
t_149 = x_148.f_0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_4d7b0abf::C0 => {
r_151 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
}
__nm_Tstd_Option_4d7b0abf::C1(__f0) => {
v_150 = __f0.clone();
r_151 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u(cp_1, v_150);
}
_ => {
__nm_trap();
}
}
}
x_152 = r_151;
t_153 = t_149.f_3.clone();
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_155 = x_152.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_154 = __f0.clone();
r_155 = t_149.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
x_156 = r_155;
t_157 = t_149.f_3.clone();
{ let __nm_s = t_157;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
{ let __nm_s = x_152;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_159 = t_149.f_4.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_158 = __f0.clone();
r_159 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("AnchorMismatch"))) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_159;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_160 = __f0.clone();
r_161 = t_149.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_162 = r_161;
t_163 = t_149.f_0.clone();
t_164 = t_149.f_1.clone();
t_165 = t_149.f_2.clone();
{ let __nm_s = x_156.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_167 = 1u8;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_166 = __f0.clone();
r_167 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_163, f_1: t_164, f_2: t_165, f_3: x_156, f_4: x_162, f_5: r_167 };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>, mut a1: Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport {
let mut t_0: Big = Big::default();
let mut t_1: u64 = 0u64;
let mut t_2: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_5: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_6: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut t_7: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut t_8: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_13: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut t_20: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_24: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_25: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_30: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_31: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_35: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_36: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_39: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_40: Big = Big::default();
let mut t_41: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_44: Big = Big::default();
let mut t_45: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_storage_api_AuditEntry = Tstrata_storage_api_AuditEntry::__nm_zero();
let mut t_48: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut x_56: u8 = 0u8;
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_61: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_62: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_63: u8 = 0u8;
let mut t_64: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_67: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_68: u64 = 0u64;
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_72: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_73: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_74: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_75: u8 = 0u8;
let mut t_76: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_77: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_78: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_79: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_80: u64 = 0u64;
let mut t_81: u64 = 0u64;
let mut x_82: u64 = 0u64;
let mut t_83: u64 = 0u64;
let mut t_84: u8 = 0u8;
let mut x_85: u8 = 0u8;
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_88: u64 = 0u64;
let mut t_89: u64 = 0u64;
let mut t_90: Big = Big::default();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: u64 = 0u64;
let mut t_93: u8 = 0u8;
let mut t_94: u64 = 0u64;
let mut r_95: u64 = 0u64;
let mut t_96: Big = Big::default();
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_103: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_104: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_105: u8 = 0u8;
let mut t_106: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_107: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_108: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_109: Big = Big::default();
let mut t_110: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_114: Big = Big::default();
let mut t_115: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Tstrata_storage_api_AuditEntry = Tstrata_storage_api_AuditEntry::__nm_zero();
let mut t_118: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut x_126: u8 = 0u8;
let mut t_127: u64 = 0u64;
let mut t_128: u64 = 0u64;
let mut t_129: u64 = 0u64;
let mut t_130: u64 = 0u64;
let mut r_131: u64 = 0u64;
let mut t_132: u64 = 0u64;
let mut t_133: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_134: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_135: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_136: u8 = 0u8;
let mut t_137: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_138: u64 = 0u64;
let mut t_139: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_140: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_141: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut r_142: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut r_143: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_144: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_145: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut x_146: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut t_147: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut v_148: Tstrata_storage_api_audit_chain_AuditAnchor = Tstrata_storage_api_audit_chain_AuditAnchor::__nm_zero();
let mut r_149: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut x_150: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_151: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_152: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_153: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut x_154: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_155: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_156: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_157: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_158: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_159: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_160: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_161: u64 = 0u64;
let mut t_162: u64 = 0u64;
let mut t_163: u64 = 0u64;
let mut v_164: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_165: u8 = 0u8;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_1 = ((__nm_btos(t_0)) as u64);
t_2 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
t_3 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_4 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_1, f_1: 0u64, f_2: 0u64, f_3: t_2, f_4: t_3, f_5: 0u8 };
t_5 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
t_6 = Tstd_Tuple2_14e28803 { f_0: t_4, f_1: t_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.storage_api.audit_chain.verify_audit_chain");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
t_12 = t_7.f_0.clone();
t_13 = t_12.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_14 = t_8.f_2.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_15 = t_7.f_1.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_16 = t_12.f_0.clone();
t_17 = t_12.f_1.clone();
t_18 = (t_17).wrapping_add(1u64);
if ((((t_18) < (t_17)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_19 = t_12.f_2.clone();
t_20 = t_12.f_3.clone();
t_21 = t_12.f_4.clone();
t_22 = t_12.f_5.clone();
t_23 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_16, f_1: t_18, f_2: t_19, f_3: t_20, f_4: t_21, f_5: t_22 };
t_24 = t_7.f_1.clone();
r_36 = Tstd_Tuple2_14e28803 { f_0: t_23, f_1: t_24 };
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_25 = __f0.clone();
t_26 = t_12.f_0.clone();
t_27 = t_12.f_1.clone();
t_28 = t_12.f_2.clone();
t_29 = t_8.f_0.clone();
t_30 = Tstd_Tuple2_c305c835 { f_0: t_29, f_1: Arc::<str>::from("a line without a chain value follows chained lines") };
t_31 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_30)) };
t_32 = t_12.f_4.clone();
t_33 = t_12.f_5.clone();
t_34 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_26, f_1: t_27, f_2: t_28, f_3: t_31, f_4: t_32, f_5: t_33 };
t_35 = t_7.f_1.clone();
r_36 = Tstd_Tuple2_14e28803 { f_0: t_34, f_1: t_35 };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_36;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_37 = __f0.clone();
t_38 = t_7.f_1.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_39 = Arc::new(Vec::<Big>::new());
t_40 = Big::S(0i64);
t_41 = { let mut __t = t_39; let __v = t_40; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
t_42 = k_std_unicode_encode_7dd1ca56(t_41);
t_43 = Arc::new(Vec::<Big>::new());
t_44 = Big::S(0i64);
t_45 = { let mut __t = t_43; let __v = t_44; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
t_46 = k_std_unicode_encode_7dd1ca56(t_45);
t_47 = t_8.f_1.clone();
t_48 = k_strata_storage_api_json_AuditEntry_7008a706(t_47);
t_49 = k_strata_kernel_canon_canonical_json_57023ca2(t_48);
t_50 = __nm_cat(&*(t_46), &*(t_49));
t_51 = __nm_cat(&*(Arc::<str>::from("")), &*(t_50));
t_52 = __nm_cat(&*(t_42), &*(t_51));
t_53 = __nm_cat(&*(Arc::<str>::from("strata/audit-chain/v1")), &*(t_52));
t_54 = k_std_str_bytes_33c0a508(t_53);
t_55 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_54);
x_56 = __nm_seq(&*(t_55), &*(v_37.clone()));
if (x_56) != 0 {
t_57 = t_12.f_0.clone();
t_58 = t_12.f_1.clone();
t_59 = t_12.f_2.clone();
t_60 = (t_59).wrapping_add(1u64);
if ((((t_60) < (t_59)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_61 = t_12.f_3.clone();
t_62 = t_12.f_4.clone();
t_63 = t_12.f_5.clone();
t_64 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_57, f_1: t_58, f_2: t_60, f_3: t_61, f_4: t_62, f_5: t_63 };
t_65 = t_8.f_0.clone();
t_66 = Tstd_Tuple2_c305c835 { f_0: t_65, f_1: v_37 };
t_67 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_66)) };
r_78 = Tstd_Tuple2_14e28803 { f_0: t_64, f_1: t_67 };
} else {
t_68 = t_12.f_0.clone();
t_69 = t_12.f_1.clone();
t_70 = t_12.f_2.clone();
t_71 = t_8.f_0.clone();
t_72 = Tstd_Tuple2_c305c835 { f_0: t_71, f_1: Arc::<str>::from("the line does not hash to its chain value: it, or the line before it, was altered or removed") };
t_73 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_72)) };
t_74 = t_12.f_4.clone();
t_75 = t_12.f_5.clone();
t_76 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_68, f_1: t_69, f_2: t_70, f_3: t_73, f_4: t_74, f_5: t_75 };
t_77 = t_7.f_1.clone();
r_78 = Tstd_Tuple2_14e28803 { f_0: t_76, f_1: t_77 };
}
r_142 = r_78;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_79 = __f0.clone();
t_80 = v_79.f_0.clone();
t_81 = (t_80).wrapping_add(1u64);
if ((((t_81) < (t_80)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 overflow")));
} else {
}
x_82 = t_81;
t_83 = t_8.f_0.clone();
t_84 = (((x_82) == (t_83)) as u8);
x_85 = ((t_84) ^ (1u8));
if (x_85) != 0 {
t_86 = t_12.f_0.clone();
t_87 = t_12.f_1.clone();
t_88 = t_12.f_2.clone();
t_89 = t_8.f_0.clone();
t_90 = __nm_bofu(((x_82) as u128));
t_91 = __nm_bdec(t_90);
t_92 = t_8.f_0.clone();
t_93 = (((0u64) < (t_92)) as u8);
if (t_93) != 0 {
t_94 = t_8.f_0.clone();
if ((((1u64) > (t_94)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 underflow")));
} else {
}
r_95 = (t_94).wrapping_sub(1u64);
} else {
r_95 = 0u64;
}
t_96 = __nm_bofu(((r_95) as u128));
t_97 = __nm_bdec(t_96);
t_98 = __nm_cat(&*(t_97), &*(Arc::<str>::from(" are missing")));
t_99 = __nm_cat(&*(Arc::<str>::from(" to ")), &*(t_98));
t_100 = __nm_cat(&*(t_91), &*(t_99));
t_101 = __nm_cat(&*(Arc::<str>::from("lines ")), &*(t_100));
t_102 = Tstd_Tuple2_c305c835 { f_0: t_89, f_1: t_101 };
t_103 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_102)) };
t_104 = t_12.f_4.clone();
t_105 = t_12.f_5.clone();
t_106 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_86, f_1: t_87, f_2: t_88, f_3: t_103, f_4: t_104, f_5: t_105 };
t_107 = t_7.f_1.clone();
r_141 = Tstd_Tuple2_14e28803 { f_0: t_106, f_1: t_107 };
} else {
t_108 = Arc::new(Vec::<Big>::new());
t_109 = Big::S(0i64);
t_110 = { let mut __t = t_108; let __v = t_109; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
t_111 = k_std_unicode_encode_7dd1ca56(t_110);
t_112 = v_79.f_1.clone();
t_113 = Arc::new(Vec::<Big>::new());
t_114 = Big::S(0i64);
t_115 = { let mut __t = t_113; let __v = t_114; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
t_116 = k_std_unicode_encode_7dd1ca56(t_115);
t_117 = t_8.f_1.clone();
t_118 = k_strata_storage_api_json_AuditEntry_7008a706(t_117);
t_119 = k_strata_kernel_canon_canonical_json_57023ca2(t_118);
t_120 = __nm_cat(&*(t_116), &*(t_119));
t_121 = __nm_cat(&*(t_112), &*(t_120));
t_122 = __nm_cat(&*(t_111), &*(t_121));
t_123 = __nm_cat(&*(Arc::<str>::from("strata/audit-chain/v1")), &*(t_122));
t_124 = k_std_str_bytes_33c0a508(t_123);
t_125 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_124);
x_126 = __nm_seq(&*(t_125), &*(v_37.clone()));
t_127 = t_12.f_0.clone();
t_128 = t_12.f_1.clone();
if (x_126) != 0 {
t_129 = t_12.f_2.clone();
t_130 = (t_129).wrapping_add(1u64);
if ((((t_130) < (t_129)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*(Arc::<str>::from("u64 overflow")));
} else {
}
r_131 = t_130;
} else {
r_131 = t_12.f_2.clone();
}
if (x_126) != 0 {
r_134 = t_12.f_3.clone();
} else {
t_132 = t_8.f_0.clone();
t_133 = Tstd_Tuple2_c305c835 { f_0: t_132, f_1: Arc::<str>::from("the line does not hash to its chain value: it, or the line before it, was altered or removed") };
r_134 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_133)) };
}
t_135 = t_12.f_4.clone();
t_136 = t_12.f_5.clone();
t_137 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_127, f_1: t_128, f_2: r_131, f_3: r_134, f_4: t_135, f_5: t_136 };
if (x_126) != 0 {
t_138 = t_8.f_0.clone();
t_139 = Tstd_Tuple2_c305c835 { f_0: t_138, f_1: v_37 };
r_140 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_139)) };
} else {
r_140 = t_7.f_1.clone();
}
r_141 = Tstd_Tuple2_14e28803 { f_0: t_137, f_1: r_140 };
}
r_142 = r_141;
}
_ => {
__nm_trap();
}
}
}
r_143 = r_142;
}
_ => {
__nm_trap();
}
}
}
r_145 = r_143;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_144 = __f0.clone();
r_145 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_145;
t_9 = (t_9).wrapping_add(1u64);
}
x_146 = t_7;
t_147 = x_146.f_0.clone();
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstd_Option_4d7b0abf::C0 => {
r_149 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
}
__nm_Tstd_Option_4d7b0abf::C1(__f0) => {
v_148 = __f0.clone();
r_149 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u(a0, v_148);
}
_ => {
__nm_trap();
}
}
}
x_150 = r_149;
t_151 = t_147.f_3.clone();
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_153 = x_150.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_152 = __f0.clone();
r_153 = t_147.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
x_154 = r_153;
t_155 = t_147.f_3.clone();
{ let __nm_s = t_155;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
{ let __nm_s = x_150;
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_157 = t_147.f_4.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_156 = __f0.clone();
r_157 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("AnchorMismatch"))) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_157;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_158 = __f0.clone();
r_159 = t_147.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_160 = r_159;
t_161 = t_147.f_0.clone();
t_162 = t_147.f_1.clone();
t_163 = t_147.f_2.clone();
{ let __nm_s = x_154.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_165 = 1u8;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_164 = __f0.clone();
r_165 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_161, f_1: t_162, f_2: t_163, f_3: x_154, f_4: x_160, f_5: r_165 };
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c, mut a4: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut x_0: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut v_1: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut v_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_8: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_9: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_11: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_13: Tstd_Tuple2_4db8d1a6 = Tstd_Tuple2_4db8d1a6::__nm_zero();
let mut r_14: Tstd_Tuple2_4db8d1a6 = Tstd_Tuple2_4db8d1a6::__nm_zero();
x_0 = k_strata_kernel_read_read_with_stats_08389071_u(a0.clone(), a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = x_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_65680078::C0(__f0) => {
v_1 = __f0.clone();
r_14 = Tstd_Tuple2_4db8d1a6 { f_0: x_0, f_1: a4 };
}
__nm_Tstrata_types_Result_65680078::C1(__f0) => {
v_2 = __f0.clone();
t_3 = v_2.f_0.clone();
t_4 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_5 = k_strata_types_ErrorKind_eq_2f326402_u(t_3, t_4);
if (t_5) != 0 {
t_6 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u(a0, a1, a2, a3);
t_7 = k_std_array_concat_9cd32787_u(a4, t_6);
t_8 = v_2.f_3.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_11 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
r_11 = { let mut __t = t_10; let __v = v_9; __nm_push("strata.storage_api.covering.read_asking_with_stats", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_12 = k_std_array_concat_9cd32787_u(t_7, r_11);
r_13 = Tstd_Tuple2_4db8d1a6 { f_0: x_0, f_1: t_12 };
} else {
r_13 = Tstd_Tuple2_4db8d1a6 { f_0: x_0, f_1: a4 };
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

pub fn k_strata_storage_api_covering_read_asking_b5dea699(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>> { k_strata_storage_api_covering_read_asking_b5dea699_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>>) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_l_0(mut cp_9: Tstrata_types_State, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6> { k_strata_storage_api_covering_read_asking_b5dea699_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_l_1(mut cp_7: Tstrata_types_State, mut cp_8: Tstrata_types_ReadRequest, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6> {
return { let __c0 = cp_7; let __c1 = cp_8; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_StateNeed>>| -> Tstd_Tuple2_4db8d1a6 { k_strata_storage_api_covering_read_asking_b5dea699_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_l_2(mut cp_3: Tstrata_types_State, mut cp_4: Tstrata_types_ReadRequest, mut cp_5: Tstrata_types_Context, mut a0: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut t_6: Tstd_Option_bb81b09c = Tstd_Option_bb81b09c::__nm_zero();
t_6 = Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) };
return k_strata_storage_api_covering_read_asking__33d0a9c5_u(cp_3, cp_4, cp_5, t_6, a0);
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut t_0: Tstd_Option_bb81b09c = Tstd_Option_bb81b09c::__nm_zero();
t_0 = Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) };
return k_strata_storage_api_covering_read_asking__33d0a9c5_u(a0, a1, a2, t_0, a3);
}

pub fn k_strata_storage_api_generation_Generation_cf74b15c(mut a0: Tstrata_storage_api_generation_Generation) -> Arc<str> {
let mut t_0: u128 = 0u128;
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_17: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
let mut t_18: Arc<Vec<Big>> = Arc::new(Vec::new());
t_0 = a0.f_0.clone();
x_1 = __nm_bofu(((t_0) as u128));
t_2 = Big::S(32i64);
t_17 = { let __c0 = x_1; (Arc::new(move |_a0: Big| -> Big { k_strata_storage_api_generation_Generation_cf74b15c_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_18 = k_std_array_tabulate_29d1614a_u(t_2, t_17);
return k_std_unicode_encode_7dd1ca56(t_18);
}

pub fn k_strata_storage_api_generation_Generation_cf74b15c_l_3(mut cp_4: Big, mut a0: Big) -> Big {
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut x_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut r_16: Big = Big::default();
t_5 = Big::S(16i64);
t_6 = Big::S(31i64);
t_7 = __nm_bsub(t_6, a0);
t_8 = k_std_int_pow_4110ee14_u(t_5, t_7);
x_9 = k_std_int_div_floor_d732bf73_u(cp_4, t_8);
t_10 = Big::S(16i64);
x_11 = k_std_int_mod_floor_9270e5cf_u(x_9, t_10);
t_12 = Big::S(10i64);
t_13 = __nm_blt(x_11.clone(), t_12);
if (t_13) != 0 {
t_14 = Big::S(48i64);
r_16 = __nm_badd(x_11, t_14);
} else {
t_15 = Big::S(87i64);
r_16 = __nm_badd(x_11, t_15);
}
return r_16;
}

pub fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1(mut a0: Tstrata_storage_api_jobs_ExceptionKind) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_ExceptionKind::C0 => {
r_0 = Arc::<str>::from("declined");
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C1 => {
r_0 = Arc::<str>::from("held");
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C2 => {
r_0 = Arc::<str>::from("parked");
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C3 => {
r_0 = Arc::<str>::from("dead-lettered");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19(mut a0: Arc<str>) -> Tstd_Option_1758e262 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut r_8: Tstd_Option_1758e262 = Tstd_Option_1758e262::__nm_zero();
let mut r_9: Tstd_Option_1758e262 = Tstd_Option_1758e262::__nm_zero();
let mut r_10: Tstd_Option_1758e262 = Tstd_Option_1758e262::__nm_zero();
let mut r_11: Tstd_Option_1758e262 = Tstd_Option_1758e262::__nm_zero();
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("declined")));
if (t_0) != 0 {
t_1 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C0) };
r_11 = Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_1)) };
} else {
t_2 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("held")));
if (t_2) != 0 {
t_3 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C1) };
r_10 = Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_3)) };
} else {
t_4 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("parked")));
if (t_4) != 0 {
t_5 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C2) };
r_9 = Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_5)) };
} else {
t_6 = __nm_seq(&*(a0), &*(Arc::<str>::from("dead-lettered")));
if (t_6) != 0 {
t_7 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C3) };
r_8 = Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_7)) };
} else {
r_8 = Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C0) };
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

pub fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9(mut a0: Tstrata_storage_api_jobs_JobState) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_JobState::C0 => {
r_0 = Arc::<str>::from("waiting");
}
__nm_Tstrata_storage_api_jobs_JobState::C1 => {
r_0 = Arc::<str>::from("leased");
}
__nm_Tstrata_storage_api_jobs_JobState::C2 => {
r_0 = Arc::<str>::from("completed");
}
__nm_Tstrata_storage_api_jobs_JobState::C3 => {
r_0 = Arc::<str>::from("failed");
}
__nm_Tstrata_storage_api_jobs_JobState::C4 => {
r_0 = Arc::<str>::from("cancelled");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f(mut a0: Arc<str>) -> Tstd_Option_05a0cbd6 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut r_10: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
let mut r_11: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
let mut r_12: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
let mut r_13: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
let mut r_14: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("waiting")));
if (t_0) != 0 {
t_1 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
r_14 = Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_1)) };
} else {
t_2 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("leased")));
if (t_2) != 0 {
t_3 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
r_13 = Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_3)) };
} else {
t_4 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("completed")));
if (t_4) != 0 {
t_5 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C2) };
r_12 = Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_5)) };
} else {
t_6 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("failed")));
if (t_6) != 0 {
t_7 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C3) };
r_11 = Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_7)) };
} else {
t_8 = __nm_seq(&*(a0), &*(Arc::<str>::from("cancelled")));
if (t_8) != 0 {
t_9 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C4) };
r_10 = Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_9)) };
} else {
r_10 = Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C0) };
}
r_11 = r_10;
}
r_12 = r_11;
}
r_13 = r_12;
}
r_14 = r_13;
}
return r_14;
}

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433(mut a0: Tstrata_storage_api_jobs_RunState) -> Arc<str> {
let mut r_0: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_RunState::C0 => {
r_0 = Arc::<str>::from("running");
}
__nm_Tstrata_storage_api_jobs_RunState::C1 => {
r_0 = Arc::<str>::from("waiting");
}
__nm_Tstrata_storage_api_jobs_RunState::C2 => {
r_0 = Arc::<str>::from("awaiting-approval");
}
__nm_Tstrata_storage_api_jobs_RunState::C3 => {
r_0 = Arc::<str>::from("compensating");
}
__nm_Tstrata_storage_api_jobs_RunState::C4 => {
r_0 = Arc::<str>::from("completed");
}
__nm_Tstrata_storage_api_jobs_RunState::C5 => {
r_0 = Arc::<str>::from("failed");
}
__nm_Tstrata_storage_api_jobs_RunState::C6 => {
r_0 = Arc::<str>::from("cancelled");
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a(mut a0: Arc<str>) -> Tstd_Option_ae842b6e {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
let mut r_14: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_15: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_16: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_17: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_18: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_19: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_20: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
t_0 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("running")));
if (t_0) != 0 {
t_1 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C0) };
r_20 = Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_1)) };
} else {
t_2 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("waiting")));
if (t_2) != 0 {
t_3 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C1) };
r_19 = Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_3)) };
} else {
t_4 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("awaiting-approval")));
if (t_4) != 0 {
t_5 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C2) };
r_18 = Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_5)) };
} else {
t_6 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("compensating")));
if (t_6) != 0 {
t_7 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C3) };
r_17 = Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_7)) };
} else {
t_8 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("completed")));
if (t_8) != 0 {
t_9 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C4) };
r_16 = Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_9)) };
} else {
t_10 = __nm_seq(&*(a0.clone()), &*(Arc::<str>::from("failed")));
if (t_10) != 0 {
t_11 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C5) };
r_15 = Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_11)) };
} else {
t_12 = __nm_seq(&*(a0), &*(Arc::<str>::from("cancelled")));
if (t_12) != 0 {
t_13 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C6) };
r_14 = Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_13)) };
} else {
r_14 = Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C0) };
}
r_15 = r_14;
}
r_16 = r_15;
}
r_17 = r_16;
}
r_18 = r_17;
}
r_19 = r_18;
}
r_20 = r_19;
}
return r_20;
}

pub fn k_strata_storage_api_json_AuditEntry_7008a706(mut a0: Tstrata_storage_api_AuditEntry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: i64 = 0i64;
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_i64_7274323c(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("at"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("kind"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("event"), t_11);
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = a0.f_3.clone();
t_15 = k_strata_kernel_json_str_a5e0b490(t_14);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, Arc::<str>::from("correlation"), t_15);
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = a0.f_4.clone();
t_19 = k_strata_kernel_json_str_a5e0b490(t_18);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, Arc::<str>::from("data"), t_19);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

pub fn k_strata_storage_api_ledger_audit_KIND_24e505f9(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("audit");
}

pub fn k_strata_storage_api_ledger_audit_VERIFICA_35fba551(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger.verification");
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f(mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>> { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>>>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_0(mut cp_76: Tstrata_types_Context, mut a0: Arc<str>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>> {
return { let __c0 = cp_76; let __c1 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>> { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_1(mut cp_74: Tstrata_types_Context, mut cp_75: Arc<str>, mut a0: u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>> {
return { let __c0 = cp_74; let __c1 = cp_75; let __c2 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry> { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_2(mut cp_71: Tstrata_types_Context, mut cp_72: Arc<str>, mut cp_73: u64, mut a0: u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry> {
return { let __c0 = cp_71; let __c1 = cp_72; let __c2 = cp_73; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_b9ebf055| -> Tstrata_storage_api_AuditEntry { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_3(mut cp_4: Tstrata_types_Context, mut cp_15: Arc<str>, mut cp_18: u64, mut cp_23: u64, mut a0: Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry {
let mut x_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_6: Arc<str> = Arc::<str>::from("");
let mut x_7: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Big = Big::default();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Big = Big::default();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_27: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_28: Tstd_Tuple3_0ea3244b = Tstd_Tuple3_0ea3244b::__nm_zero();
let mut r_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: i64 = 0i64;
let mut t_36: Big = Big::default();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_40: Tstd_Tuple3_0ea3244b = Tstd_Tuple3_0ea3244b::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_43: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_44: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: Big = Big::default();
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_57: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_58: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_60: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_61: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_64: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_66: i64 = 0i64;
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_70: Arc<str> = Arc::<str>::from("");
x_5 = cp_4.f_3.clone();
x_6 = cp_4.f_4.clone();
x_7 = cp_4.f_1.clone();
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_std_map_empty_0cbb3f3c();
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(cp_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_13, t_14, Arc::<str>::from("scope"), t_16);
t_19 = __nm_bofu(((cp_18) as u128));
t_20 = __nm_bdec(t_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_12, t_17, Arc::<str>::from("accounts"), t_21);
t_24 = __nm_bofu(((cp_23) as u128));
t_25 = __nm_bdec(t_24);
t_26 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_25)) };
t_27 = k_std_map_insert_a965dc39_u(t_11, t_22, Arc::<str>::from("entries"), t_26);
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b9ebf055::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
v_28 = __f0.clone();
r_29 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_30 = ((r_29) ^ (1u8));
t_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_30)) };
t_32 = k_std_map_insert_a965dc39_u(t_10, t_27, Arc::<str>::from("ok"), t_31);
t_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(x_6.clone())) };
t_34 = k_std_map_insert_a965dc39_u(t_9, t_32, Arc::<str>::from("correlation"), t_33);
t_35 = x_5.f_0.clone();
t_36 = __nm_bofs(((t_35) as i128));
t_37 = __nm_bdec(t_36);
t_38 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_37)) };
x_39 = k_std_map_insert_a965dc39_u(t_8, t_34, Arc::<str>::from("at"), t_38);
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_b9ebf055::C0 => {
r_58 = x_39;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
v_40 = __f0.clone();
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_43 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_44 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_45 = k_std_map_empty_0cbb3f3c();
t_46 = v_40.f_0.clone();
t_47 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_46)) };
t_48 = k_std_map_insert_a965dc39_u(t_44, t_45, Arc::<str>::from("account"), t_47);
t_49 = v_40.f_1.clone();
t_50 = __nm_bofu(((t_49) as u128));
t_51 = __nm_bdec(t_50);
t_52 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_51)) };
t_53 = k_std_map_insert_a965dc39_u(t_43, t_48, Arc::<str>::from("sequence"), t_52);
t_54 = v_40.f_2.clone();
t_55 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_54)) };
t_56 = k_std_map_insert_a965dc39_u(t_42, t_53, Arc::<str>::from("code"), t_55);
t_57 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_56)) };
r_58 = k_std_map_insert_a965dc39_u(t_41, x_39, Arc::<str>::from("first_break"), t_57);
}
_ => {
__nm_trap();
}
}
}
x_59 = r_58;
{ let __nm_s = x_7;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_64 = x_59;
}
__nm_Tstrata_types_Principal::C1 => {
r_64 = x_59;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_60 = __f0.clone();
t_61 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_62 = v_60.f_0.clone();
t_63 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_62)) };
r_64 = k_std_map_insert_a965dc39_u(t_61, x_59, Arc::<str>::from("actor"), t_63);
}
_ => {
__nm_trap();
}
}
}
x_65 = r_64;
t_66 = x_5.f_0.clone();
t_67 = k_strata_storage_api_ledger_audit_KIND_24e505f9(0u8);
t_68 = k_strata_storage_api_ledger_audit_VERIFICA_35fba551(0u8);
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_65)) };
t_70 = k_strata_kernel_json_text_9f83c7e0(t_69);
return Tstrata_storage_api_AuditEntry { f_0: t_66, f_1: t_67, f_2: t_68, f_3: x_6, f_4: t_70 };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u(mut a0: Tstrata_types_Context, mut a1: Arc<str>, mut a2: u64, mut a3: u64, mut a4: Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry {
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Big = Big::default();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_20: Tstd_Tuple3_0ea3244b = Tstd_Tuple3_0ea3244b::__nm_zero();
let mut r_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_27: i64 = 0i64;
let mut t_28: Big = Big::default();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_32: Tstd_Tuple3_0ea3244b = Tstd_Tuple3_0ea3244b::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: Big = Big::default();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_52: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_53: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_58: i64 = 0i64;
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
x_0 = a0.f_3.clone();
x_1 = a0.f_4.clone();
x_2 = a0.f_1.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = k_std_map_empty_0cbb3f3c();
t_10 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1)) };
t_11 = k_std_map_insert_a965dc39_u(t_8, t_9, Arc::<str>::from("scope"), t_10);
t_12 = __nm_bofu(((a2) as u128));
t_13 = __nm_bdec(t_12);
t_14 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_13)) };
t_15 = k_std_map_insert_a965dc39_u(t_7, t_11, Arc::<str>::from("accounts"), t_14);
t_16 = __nm_bofu(((a3) as u128));
t_17 = __nm_bdec(t_16);
t_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_17)) };
t_19 = k_std_map_insert_a965dc39_u(t_6, t_15, Arc::<str>::from("entries"), t_18);
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b9ebf055::C0 => {
r_21 = 0u8;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
v_20 = __f0.clone();
r_21 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_22 = ((r_21) ^ (1u8));
t_23 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_22)) };
t_24 = k_std_map_insert_a965dc39_u(t_5, t_19, Arc::<str>::from("ok"), t_23);
t_25 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(x_1.clone())) };
t_26 = k_std_map_insert_a965dc39_u(t_4, t_24, Arc::<str>::from("correlation"), t_25);
t_27 = x_0.f_0.clone();
t_28 = __nm_bofs(((t_27) as i128));
t_29 = __nm_bdec(t_28);
t_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_29)) };
x_31 = k_std_map_insert_a965dc39_u(t_3, t_26, Arc::<str>::from("at"), t_30);
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_b9ebf055::C0 => {
r_50 = x_31;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_37 = k_std_map_empty_0cbb3f3c();
t_38 = v_32.f_0.clone();
t_39 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_38)) };
t_40 = k_std_map_insert_a965dc39_u(t_36, t_37, Arc::<str>::from("account"), t_39);
t_41 = v_32.f_1.clone();
t_42 = __nm_bofu(((t_41) as u128));
t_43 = __nm_bdec(t_42);
t_44 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_43)) };
t_45 = k_std_map_insert_a965dc39_u(t_35, t_40, Arc::<str>::from("sequence"), t_44);
t_46 = v_32.f_2.clone();
t_47 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_46)) };
t_48 = k_std_map_insert_a965dc39_u(t_34, t_45, Arc::<str>::from("code"), t_47);
t_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_48)) };
r_50 = k_std_map_insert_a965dc39_u(t_33, x_31, Arc::<str>::from("first_break"), t_49);
}
_ => {
__nm_trap();
}
}
}
x_51 = r_50;
{ let __nm_s = x_2;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_56 = x_51;
}
__nm_Tstrata_types_Principal::C1 => {
r_56 = x_51;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_52 = __f0.clone();
t_53 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_54 = v_52.f_0.clone();
t_55 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_54)) };
r_56 = k_std_map_insert_a965dc39_u(t_53, x_51, Arc::<str>::from("actor"), t_55);
}
_ => {
__nm_trap();
}
}
}
x_57 = r_56;
t_58 = x_0.f_0.clone();
t_59 = k_strata_storage_api_ledger_audit_KIND_24e505f9(0u8);
t_60 = k_strata_storage_api_ledger_audit_VERIFICA_35fba551(0u8);
t_61 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_57)) };
t_62 = k_strata_kernel_json_text_9f83c7e0(t_61);
return Tstrata_storage_api_AuditEntry { f_0: t_58, f_1: t_59, f_2: t_60, f_3: x_1, f_4: t_62 };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1(mut a0: Tstrata_storage_api_resident_HeldHeader) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>> { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>>>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_0(mut cp_20: Tstrata_storage_api_resident_HeldHeader, mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>> {
return { let __c0 = cp_20; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>> { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_1(mut cp_18: Tstrata_storage_api_resident_HeldHeader, mut cp_19: Tstrata_types_TenantId, mut a0: Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>> {
return { let __c0 = cp_18; let __c1 = cp_19; let __c2 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState> { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_2(mut cp_15: Tstrata_storage_api_resident_HeldHeader, mut cp_16: Tstrata_types_TenantId, mut cp_17: Tstrata_types_StateRevision, mut a0: u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState> {
return { let __c0 = cp_15; let __c1 = cp_16; let __c2 = cp_17; let __c3 = a0; (Arc::new(move |_a0: u64| -> Tstrata_types_TenantState { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_TenantState>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_3(mut cp_4: Tstrata_storage_api_resident_HeldHeader, mut cp_5: Tstrata_types_TenantId, mut cp_7: Tstrata_types_StateRevision, mut cp_8: u64, mut a0: u64) -> Tstrata_types_TenantState {
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_11: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_12: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_13: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_14: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
t_6 = cp_4.f_1.clone();
t_9 = cp_4.f_2.clone();
t_10 = cp_4.f_3.clone();
t_11 = k_std_map_empty_9d4dbf2a();
t_12 = cp_4.f_4.clone();
t_13 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
t_14 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
return Tstrata_types_TenantState { f_0: cp_5, f_1: t_6, f_2: cp_7, f_3: cp_8, f_4: a0, f_5: t_9, f_6: t_10, f_7: t_11, f_8: t_12, f_9: t_13, f_10: t_14 };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u(mut a0: Tstrata_storage_api_resident_HeldHeader, mut a1: Tstrata_types_TenantId, mut a2: Tstrata_types_StateRevision, mut a3: u64, mut a4: u64) -> Tstrata_types_TenantState {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_3: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_4: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_5: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_6: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = a0.f_2.clone();
t_2 = a0.f_3.clone();
t_3 = k_std_map_empty_9d4dbf2a();
t_4 = a0.f_4.clone();
t_5 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
t_6 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
return Tstrata_types_TenantState { f_0: a1, f_1: t_0, f_2: a2, f_3: a3, f_4: a4, f_5: t_1, f_6: t_2, f_7: t_3, f_8: t_4, f_9: t_5, f_10: t_6 };
}

pub fn k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("blind:v1:");
}

pub fn k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("sealed:v1:");
}

pub fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce(mut a0: Tstrata_storage_api_sealed_Token) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_4: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_5: u32 = 0u32;
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_19: Big = Big::default();
let mut t_20: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut r_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_str_chars_34ebed42(t_0);
t_2 = Arc::new(Vec::<Arc<str>>::new());
t_3 = Tstd_Tuple2_c0727e14 { f_0: t_2, f_1: Arc::<str>::from("") };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.storage_api.sealed.Token.blind_hashes");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_1[__nm_ix(t_6)].clone();
t_9 = (((t_5) == (44u32)) as u8);
if (t_9) != 0 {
t_10 = t_4.f_1.clone();
t_11 = __nm_seq(&*(t_10), &*(Arc::<str>::from("")));
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = t_4.f_0.clone();
t_14 = t_4.f_1.clone();
r_15 = { let mut __t = t_13; let __v = t_14; __nm_push("strata.storage_api.sealed.Token.blind_hashes", &mut __t, __v); __t };
} else {
r_15 = t_4.f_0.clone();
}
r_23 = Tstd_Tuple2_c0727e14 { f_0: r_15, f_1: Arc::<str>::from("") };
} else {
t_16 = t_4.f_0.clone();
t_17 = t_4.f_1.clone();
t_18 = Arc::new(Vec::<Big>::new());
t_19 = k_std_char_code_b1b749bb(t_5);
t_20 = { let mut __t = t_18; let __v = t_19; __nm_push("strata.storage_api.sealed.Token.blind_hashes", &mut __t, __v); __t };
t_21 = k_std_unicode_encode_7dd1ca56(t_20);
t_22 = __nm_cat(&*(t_17), &*(t_21));
r_23 = Tstd_Tuple2_c0727e14 { f_0: t_16, f_1: t_22 };
}
t_4 = r_23;
t_6 = (t_6).wrapping_add(1u64);
}
t_24 = t_4.f_1.clone();
t_25 = __nm_seq(&*(t_24), &*(Arc::<str>::from("")));
t_26 = ((t_25) ^ (1u8));
if (t_26) != 0 {
t_27 = t_4.f_0.clone();
t_28 = t_4.f_1.clone();
r_29 = { let mut __t = t_27; let __v = t_28; __nm_push("strata.storage_api.sealed.Token.blind_hashes", &mut __t, __v); __t };
} else {
r_29 = t_4.f_0.clone();
}
return r_29;
}

pub fn k_strata_storage_api_sealed_blind_value_de578cf7(mut a0: Arc<str>) -> Tstrata_types_Value {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(0u8);
t_1 = __nm_cat(&*(t_0), &*(a0));
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1)) };
}

pub fn k_strata_storage_api_sealed_index_values_a15a129f(mut a0: Tstrata_types_Value) -> Tstd_Option_1153bb03 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut v_4: Tstrata_storage_api_sealed_Token = Tstrata_storage_api_sealed_Token::__nm_zero();
let mut x_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>);
let mut t_8: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut r_12: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut v_13: i64 = 0i64;
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_16: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_16 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_16 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_16 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_storage_api_sealed_parse_token_ca831549(v_2);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_5a6bc32e::C0 => {
r_12 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}
__nm_Tstd_Option_5a6bc32e::C1(__f0) => {
v_4 = __f0.clone();
x_5 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce(v_4);
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Value { k_strata_storage_api_sealed_index_values_a15a129f_l_6(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Value>) };
t_8 = Arc::new(Vec::<Tstrata_types_Value>::new());
t_9 = 0u64;
t_10 = (x_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.storage_api.sealed.index_values");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(x_5[__nm_ix(t_9)].clone()); __nm_push("strata.storage_api.sealed.index_values", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
r_12 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C1(t_8)) };
}
_ => {
__nm_trap();
}
}
}
r_16 = r_12;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_13 = __f0.clone();
r_16 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_14 = __f0.clone();
r_16 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_15 = __f0.clone();
r_16 = Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

pub fn k_strata_storage_api_sealed_index_values_a15a129f_l_6(mut a0: Arc<str>) -> Tstrata_types_Value {
return k_strata_storage_api_sealed_blind_value_de578cf7(a0);
}

pub fn k_strata_storage_api_sealed_parse_token_ca831549(mut a0: Arc<str>) -> Tstd_Option_5a6bc32e {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: u8 = 0u8;
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut x_10: Arc<str> = Arc::<str>::from("");
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u64 = 0u64;
let mut x_22: Arc<str> = Arc::<str>::from("");
let mut x_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u64 = 0u64;
let mut x_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: u64 = 0u64;
let mut x_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u64 = 0u64;
let mut x_42: Arc<str> = Arc::<str>::from("");
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: Tstrata_storage_api_sealed_Token = Tstrata_storage_api_sealed_Token::__nm_zero();
let mut r_47: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut r_48: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut r_49: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut r_50: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
t_0 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
if (t_1) != 0 {
t_2 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_3 = __nm_bofu(((__nm_sblen(&*(t_2))) as u128));
t_4 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_5 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_6 = __nm_bofu(((__nm_sblen(&*(t_5))) as u128));
t_7 = __nm_bsub(t_4, t_6);
t_8 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_8.clone(), t_3.clone()), t_7.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_9 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(t_7.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_9)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_10 = __nm_sslice(&*(a0), ((__nm_btos(t_3)) as u64), ((__nm_btos(t_7)) as u64));
x_11 = k_std_str_find_f01bda8b_u(x_10.clone(), Arc::<str>::from(":"));
t_12 = Big::S(0i64);
t_13 = __nm_blt(x_11.clone(), t_12);
if (t_13) != 0 {
r_49 = Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C0) };
} else {
t_14 = Big::S(1i64);
t_15 = __nm_badd(x_11.clone(), t_14);
t_16 = __nm_bofu(((__nm_sblen(&*(x_10.clone()))) as u128));
t_17 = Big::S(1i64);
t_18 = __nm_badd(x_11.clone(), t_17);
t_19 = __nm_bsub(t_16, t_18);
t_20 = __nm_bofu(((__nm_sblen(&*(x_10.clone()))) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), t_15.clone())) | (__nm_blt(__nm_bsub(t_20.clone(), t_15.clone()), t_19.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_21 = (((__nm_btos(t_15.clone())) as u64)).wrapping_add(((__nm_btos(t_19.clone())) as u64));
if ((((((__nm_sbound(&*(x_10.clone()), ((__nm_btos(t_15.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_10.clone()), t_21)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_22 = __nm_sslice(&*(x_10.clone()), ((__nm_btos(t_15)) as u64), ((__nm_btos(t_19)) as u64));
x_23 = k_std_str_find_f01bda8b_u(x_22.clone(), Arc::<str>::from(":"));
t_24 = Big::S(0i64);
t_25 = __nm_blt(x_23.clone(), t_24);
if (t_25) != 0 {
r_48 = Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C0) };
} else {
t_26 = Big::S(0i64);
t_27 = __nm_bofu(((__nm_sblen(&*(x_10.clone()))) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(x_11.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), t_26.clone())) | (__nm_blt(__nm_bsub(t_27.clone(), t_26.clone()), x_11.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_28 = (((__nm_btos(t_26.clone())) as u64)).wrapping_add(((__nm_btos(x_11.clone())) as u64));
if ((((((__nm_sbound(&*(x_10.clone()), ((__nm_btos(t_26.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_10.clone()), t_28)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_29 = __nm_sslice(&*(x_10), ((__nm_btos(t_26)) as u64), ((__nm_btos(x_11)) as u64));
t_30 = Big::S(0i64);
t_31 = __nm_bofu(((__nm_sblen(&*(x_22.clone()))) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (((__nm_blt(x_23.clone(), Big::S(0i64))) | (((__nm_blt(t_31.clone(), t_30.clone())) | (__nm_blt(__nm_bsub(t_31.clone(), t_30.clone()), x_23.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_32 = (((__nm_btos(t_30.clone())) as u64)).wrapping_add(((__nm_btos(x_23.clone())) as u64));
if ((((((__nm_sbound(&*(x_22.clone()), ((__nm_btos(t_30.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_22.clone()), t_32)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_33 = __nm_sslice(&*(x_22.clone()), ((__nm_btos(t_30)) as u64), ((__nm_btos(x_23.clone())) as u64));
t_34 = Big::S(1i64);
t_35 = __nm_badd(x_23.clone(), t_34);
t_36 = __nm_bofu(((__nm_sblen(&*(x_22.clone()))) as u128));
t_37 = Big::S(1i64);
t_38 = __nm_badd(x_23, t_37);
t_39 = __nm_bsub(t_36, t_38);
t_40 = __nm_bofu(((__nm_sblen(&*(x_22.clone()))) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_35.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_35.clone()), t_39.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_41 = (((__nm_btos(t_35.clone())) as u64)).wrapping_add(((__nm_btos(t_39.clone())) as u64));
if ((((((__nm_sbound(&*(x_22.clone()), ((__nm_btos(t_35.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_22.clone()), t_41)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_42 = __nm_sslice(&*(x_22), ((__nm_btos(t_35)) as u64), ((__nm_btos(t_39)) as u64));
t_43 = __nm_seq(&*(x_29.clone()), &*(Arc::<str>::from("")));
t_44 = __nm_seq(&*(x_42.clone()), &*(Arc::<str>::from("")));
t_45 = ((t_43) | (t_44));
if (t_45) != 0 {
r_47 = Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C0) };
} else {
t_46 = Tstrata_storage_api_sealed_Token { f_0: x_29, f_1: x_33, f_2: x_42 };
r_47 = Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C1(t_46)) };
}
r_48 = r_47;
}
r_49 = r_48;
}
r_50 = r_49;
} else {
r_50 = Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C0) };
}
return r_50;
}

pub fn k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_storage_api_segment_jobs_day_star_0fcc8f6a(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: i64 = 0i64;
let mut t_1: Big = Big::default();
let mut t_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
t_0 = a0.f_0.clone();
t_1 = __nm_bofs(((t_0) as i128));
t_2 = k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(0u8);
t_3 = __nm_bofs(((t_2) as i128));
t_4 = k_std_int_div_euclid_e279a2e8_u(t_1, t_3);
if (((__nm_blt(t_4.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_4.clone())))) != 0 {
__nm_fail("strata.storage_api.segment_jobs.day_start", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_5 = ((__nm_btos(t_4)) as i64);
t_6 = k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(0u8);
t_7 = (t_5).wrapping_mul(t_6);
return Tstrata_types_Timestamp { f_0: t_7 };
}

pub fn k_strata_storage_api_segment_jobs_next_day_d71adf15(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_1: i64 = 0i64;
let mut t_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
t_0 = k_strata_storage_api_segment_jobs_day_star_0fcc8f6a(a0);
t_1 = t_0.f_0.clone();
t_2 = k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(0u8);
t_3 = (t_1).wrapping_add(t_2);
return Tstrata_types_Timestamp { f_0: t_3 };
}

pub fn k_strata_storage_api_writer_FENCED_6bdeae30(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("the tenant is now written by another writer; nothing was committed, send the request again");
}

pub fn k_strata_storage_api_writer_is_fenced_2cd687c1(mut a0: Tstrata_storage_api_ExecuteError) -> u8 {
let mut v_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_1: Tstrata_storage_api_StoreError = Tstrata_storage_api_StoreError::__nm_zero();
let mut v_2: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut v_3: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut v_4: Tstd_Option_e0e5a386 = Tstd_Option_e0e5a386::__nm_zero();
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_storage_api_ExecuteError::C0(__f0) => {
v_0 = __f0.clone();
r_11 = 0u8;
}
__nm_Tstrata_storage_api_ExecuteError::C1(__f0) => {
v_1 = __f0.clone();
{ let __nm_s = v_1;
match &*__nm_s.v {
__nm_Tstrata_storage_api_StoreError::C0(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_10 = 0u8;
}
__nm_Tstrata_storage_api_StoreError::C1(__f0) => {
v_5 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_storage_api_StoreError::C2(__f0) => {
v_6 = __f0.clone();
r_10 = 0u8;
}
__nm_Tstrata_storage_api_StoreError::C3(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_storage_api_writer_FENCED_6bdeae30(0u8);
r_10 = __nm_seq(&*(v_7), &*(t_8));
}
__nm_Tstrata_storage_api_StoreError::C4(__f0) => {
v_9 = __f0.clone();
r_10 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_11 = r_10;
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

