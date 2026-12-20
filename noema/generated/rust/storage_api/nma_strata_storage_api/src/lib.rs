#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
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
pub f_1: Arc<String>,
pub f_2: Arc<String>,
pub f_3: Arc<String>,
pub f_4: Arc<String>,
}

impl Tstrata_storage_api_AuditEntry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_AuditEntry { f_0: 0i64, f_1: Arc::new(String::new()), f_2: Arc::new(String::new()), f_3: Arc::new(String::new()), f_4: Arc::new(String::new()) } }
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
pub fn __nm_zero() -> Self { Tstrata_storage_api_ExecuteError { v: Arc::new(__nm_Tstrata_storage_api_ExecuteError::C0(Tstrata_types_DomainError { f_0: Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) }, f_1: Arc::new(String::new()), f_2: Arc::new(Vec::new()), f_3: Tstd_Option_d7d56b19 { v: Arc::new(__nm_Tstd_Option_d7d56b19::C0) } })) } }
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
C1(Arc<String>),
C2(Arc<String>),
C3(Arc<String>),
C4(Arc<String>),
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
pub f_1: Arc<String>,
pub f_2: i64,
}

impl Tstrata_storage_api_audit_chain_AuditAnchor {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_audit_chain_AuditAnchor { f_0: 0u64, f_1: Arc::new(String::new()), f_2: 0i64 } }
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
pub fn __nm_zero() -> Self { Tstrata_storage_api_audit_chain_ChainedAuditEntry { f_0: 0u64, f_1: Tstrata_storage_api_AuditEntry { f_0: 0i64, f_1: Arc::new(String::new()), f_2: Arc::new(String::new()), f_3: Arc::new(String::new()), f_4: Arc::new(String::new()) }, f_2: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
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
pub f_1: Arc<String>,
pub f_2: Tstrata_types_TenantSchema,
pub f_3: Tstd_Map_b4c7e4e8,
pub f_4: Tstd_Option_f1560149,
}

impl Tstrata_storage_api_resident_HeldHeader {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_resident_HeldHeader { f_0: Tstrata_storage_api_generation_Generation { f_0: 0u128, f_1: 0u64 }, f_1: Arc::new(String::new()), f_2: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_3: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_sealed_Token {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: Arc<String>,
}

impl Tstrata_storage_api_sealed_Token {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_sealed_Token { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: Arc::new(String::new()) } }
}

pub fn k_strata_storage_api_PrincipalRemoval_is_e_456cc326(mut a0: Tstrata_storage_api_PrincipalRemoval) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
t_0 = (((a0.f_0) == (0u64)) as u8);
t_1 = (((a0.f_1) == (0u64)) as u8);
t_2 = (((a0.f_2) == (0u64)) as u8);
t_3 = (((a0.f_3) == (0u64)) as u8);
t_4 = (((a0.f_4) == (0u64)) as u8);
t_5 = (((a0.f_5) == (0u64)) as u8);
t_6 = (((a0.f_6) == (0u64)) as u8);
t_7 = (((a0.f_7) == (0u64)) as u8);
t_8 = (((a0.f_8) == (0u64)) as u8);
t_9 = (((a0.f_9) == (0u64)) as u8);
t_10 = ((t_8) & (t_9));
t_11 = ((t_7) & (t_10));
t_12 = ((t_6) & (t_11));
t_13 = ((t_5) & (t_12));
t_14 = ((t_4) & (t_13));
t_15 = ((t_3) & (t_14));
t_16 = ((t_2) & (t_15));
t_17 = ((t_1) & (t_16));
return ((t_0) & (t_17));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>, mut a1: Tstrata_storage_api_audit_chain_AuditAnchor) -> Tstd_Option_f6b598a7 {
let mut t_0: u64 = 0u64;
let mut t_1: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut v_5: Arc<String> = Arc::new(String::new());
let mut t_6: u8 = 0u8;
let mut r_7: u64 = 0u64;
let mut r_8: u64 = 0u64;
let mut x_9: u64 = 0u64;
let mut t_10: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut t_11: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut t_12: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut r_17: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut v_18: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut r_19: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut x_20: Tstd_Option_989b34ae = Tstd_Option_989b34ae::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: u64 = 0u64;
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Big = Big::default();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Big = Big::default();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: u64 = 0u64;
let mut t_31: Big = Big::default();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Big = Big::default();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Big = Big::default();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut v_53: Tstrata_storage_api_audit_chain_ChainedAuditEntry = Tstrata_storage_api_audit_chain_ChainedAuditEntry::__nm_zero();
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Big = Big::default();
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut v_61: Arc<String> = Arc::new(String::new());
let mut t_62: u8 = 0u8;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Big = Big::default();
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<String> = Arc::new(String::new());
let mut t_67: Arc<String> = Arc::new(String::new());
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_70: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_71: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_72: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_73: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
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
{ let __nm_s = t_1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_8 = t_0;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_5 = __f0;
t_6 = (((t_0) < (t_1.f_0.clone())) as u8);
if (t_6) != 0 {
r_7 = t_1.f_0;
} else {
r_7 = t_0;
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
t_0 = r_8;
t_2 = (t_2).wrapping_add(1u64);
}
x_9 = t_0;
t_10 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kbad055ad();
t_11 = t_10;
t_13 = 0u64;
t_14 = (a0.len() as u64);
'l_L_15: loop {
__nm_tick("strata.storage_api.audit_chain.anchor_break");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = a0[__nm_ix(t_13)].clone();
{ let __nm_s = t_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_989b34ae::C0 => {
t_16 = (((t_12.f_0.clone()) == (a1.f_0.clone())) as u8);
if (t_16) != 0 {
r_17 = Tstd_Option_989b34ae { v: Arc::new(__nm_Tstd_Option_989b34ae::C1(t_12)) };
} else {
r_17 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kbad055ad();
}
r_19 = r_17;
}
__nm_Tstd_Option_989b34ae::C1(__f0) => {
v_18 = __f0.clone();
r_19 = t_11;
}
_ => {
__nm_trap();
}
}
}
t_11 = r_19;
t_13 = (t_13).wrapping_add(1u64);
}
x_20 = t_11;
t_21 = (((x_9) < (a1.f_0.clone())) as u8);
if (t_21) != 0 {
t_22 = (x_9).wrapping_add(1u64);
if ((((t_22) < (x_9)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.anchor_break", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_23 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3be356();
t_24 = __nm_bofu(((x_9) as u128));
t_25 = __nm_bdec(t_24);
t_26 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2c5f93dd();
t_27 = __nm_bofu(((a1.f_0.clone()) as u128));
t_28 = __nm_bdec(t_27);
t_29 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kd14a091f();
t_30 = (x_9).wrapping_add(1u64);
if ((((t_30) < (x_9)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.anchor_break", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_31 = __nm_bofu(((t_30) as u128));
t_32 = __nm_bdec(t_31);
t_33 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2f34726d();
t_34 = __nm_bofu(((a1.f_0) as u128));
t_35 = __nm_bdec(t_34);
t_36 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k78cf4a74();
t_37 = __nm_cat(t_35, &*{t_36});
t_38 = __nm_cat(t_33, &*{t_37});
t_39 = __nm_cat(t_32, &*{t_38});
t_40 = __nm_cat(t_29, &*{t_39});
t_41 = __nm_cat(t_28, &*{t_40});
t_42 = __nm_cat(t_26, &*{t_41});
t_43 = __nm_cat(t_25, &*{t_42});
t_44 = __nm_cat(t_23, &*{t_43});
t_45 = Tstd_Tuple2_c305c835 { f_0: t_22, f_1: t_44 };
r_73 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_45)) };
} else {
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_989b34ae::C0 => {
t_46 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k98500f2d();
t_47 = __nm_bofu(((a1.f_0.clone()) as u128));
t_48 = __nm_bdec(t_47);
t_49 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3de196();
t_50 = __nm_cat(t_48, &*{t_49});
t_51 = __nm_cat(t_46, &*{t_50});
t_52 = Tstd_Tuple2_c305c835 { f_0: a1.f_0, f_1: t_51 };
r_72 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_52)) };
}
__nm_Tstd_Option_989b34ae::C1(__f0) => {
v_53 = __f0;
{ let __nm_s = v_53.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
t_54 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k98500f2d();
t_55 = __nm_bofu(((a1.f_0.clone()) as u128));
t_56 = __nm_bdec(t_55);
t_57 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3de196();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = __nm_cat(t_54, &*{t_58});
t_60 = Tstd_Tuple2_c305c835 { f_0: a1.f_0, f_1: t_59 };
r_71 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_60)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_61 = __f0;
t_62 = __nm_seq(&*{v_61}, &*{a1.f_1});
if (t_62) != 0 {
r_70 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kcb59129a();
} else {
t_63 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k98500f2d();
t_64 = __nm_bofu(((a1.f_0.clone()) as u128));
t_65 = __nm_bdec(t_64);
t_66 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3de196();
t_67 = __nm_cat(t_65, &*{t_66});
t_68 = __nm_cat(t_63, &*{t_67});
t_69 = Tstd_Tuple2_c305c835 { f_0: a1.f_0, f_1: t_68 };
r_70 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_69)) };
}
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
return r_73;
}

fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2c5f93dd__nm_init() -> Arc<String> {
return Arc::new(String::from(", behind the anchored head at line "));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2c5f93dd() -> Arc<String> { __nm_konst(2123406770098342511u64, "k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2c5f93dd", k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2c5f93dd__nm_init) }

fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2f34726d__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2f34726d() -> Arc<String> { __nm_konst(8364142603977729252u64, "k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2f34726d", k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k2f34726d__nm_init) }

fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3be356__nm_init() -> Arc<String> {
return Arc::new(String::from("AnchorMismatch: the chain ends at line "));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3be356() -> Arc<String> { __nm_konst(10430451529062287532u64, "k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3be356", k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3be356__nm_init) }

fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3de196__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not the line that was anchored"));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3de196() -> Arc<String> { __nm_konst(7933401930922939444u64, "k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3de196", k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k5e3de196__nm_init) }

fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k78cf4a74__nm_init() -> Arc<String> {
return Arc::new(String::from(" are lost"));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k78cf4a74() -> Arc<String> { __nm_konst(10612096108631747250u64, "k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k78cf4a74", k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k78cf4a74__nm_init) }

fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k98500f2d__nm_init() -> Arc<String> {
return Arc::new(String::from("AnchorMismatch: line "));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k98500f2d() -> Arc<String> { __nm_konst(3583323123795170419u64, "k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k98500f2d", k_strata_storage_api_audit_chain_anchor_br_1514d483_u_k98500f2d__nm_init) }

fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kbad055ad__nm_init() -> Tstd_Option_989b34ae {
return Tstd_Option_989b34ae { v: Arc::new(__nm_Tstd_Option_989b34ae::C0) };
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kbad055ad() -> Tstd_Option_989b34ae { __nm_konst(5472279842758601542u64, "k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kbad055ad", k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kbad055ad__nm_init) }

fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kcb59129a__nm_init() -> Tstd_Option_f6b598a7 {
return Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kcb59129a() -> Tstd_Option_f6b598a7 { __nm_konst(11822268320794652184u64, "k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kcb59129a", k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kcb59129a__nm_init) }

fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kd14a091f__nm_init() -> Arc<String> {
return Arc::new(String::from("; lines "));
}

pub fn k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kd14a091f() -> Arc<String> { __nm_konst(11659013500881434442u64, "k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kd14a091f", k_strata_storage_api_audit_chain_anchor_br_1514d483_u_kd14a091f__nm_init) }

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f(mut a0: Arc<Vec<Tstrata_storage_api_audit_chain_ChainedAuditEntry>>) -> Arc<dyn Fn(Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_4d7b0abf| -> Tstrata_storage_api_audit_chain_AuditChainReport { k_strata_storage_api_audit_chain_verify_au_e7502a5f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_4d7b0abf) -> Tstrata_storage_api_audit_chain_AuditChainReport>) };
}

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_k1da2861b__nm_init() -> Arc<String> {
return Arc::new(String::from(" are missing"));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_k1da2861b() -> Arc<String> { __nm_konst(17957087889658495107u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_k1da2861b", k_strata_storage_api_audit_chain_verify_au_e7502a5f_k1da2861b__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_k2b5a175b__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_k2b5a175b() -> Tstd_Option_ac72a09a { __nm_konst(12654879038038966498u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_k2b5a175b", k_strata_storage_api_audit_chain_verify_au_e7502a5f_k2b5a175b__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_k382ec6ed__nm_init() -> Arc<String> {
return Arc::new(String::from("the line does not hash to its chain value: it, or the line before it, was altered or removed"));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_k382ec6ed() -> Arc<String> { __nm_konst(11323120159418073300u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_k382ec6ed", k_strata_storage_api_audit_chain_verify_au_e7502a5f_k382ec6ed__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_k945682e4__nm_init() -> Arc<String> {
return Arc::new(String::from("lines "));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_k945682e4() -> Arc<String> { __nm_konst(14615839956740403820u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_k945682e4", k_strata_storage_api_audit_chain_verify_au_e7502a5f_k945682e4__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kb840950f__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kb840950f() -> Arc<String> { __nm_konst(5547824517015602405u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_kb840950f", k_strata_storage_api_audit_chain_verify_au_e7502a5f_kb840950f__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kbf30d880__nm_init() -> Arc<String> {
return Arc::new(String::from("strata/audit-chain/v1"));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kbf30d880() -> Arc<String> { __nm_konst(6515285301991051471u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_kbf30d880", k_strata_storage_api_audit_chain_verify_au_e7502a5f_kbf30d880__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd4c50359__nm_init() -> Arc<String> {
return Arc::new(String::from("a line without a chain value follows chained lines"));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd4c50359() -> Arc<String> { __nm_konst(12100856078590044164u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd4c50359", k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd4c50359__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd943351d__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd943351d() -> Arc<String> { __nm_konst(13548467495357114046u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd943351d", k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd943351d__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kecbbb3e9__nm_init() -> Tstd_Option_f6b598a7 {
return Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kecbbb3e9() -> Tstd_Option_f6b598a7 { __nm_konst(3817014782919015222u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_kecbbb3e9", k_strata_storage_api_audit_chain_verify_au_e7502a5f_kecbbb3e9__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("AnchorMismatch")))) };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54() -> Tstd_Option_ac72a09a { __nm_konst(10590327241213086900u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54", k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd() -> Arc<Vec<Big>> { __nm_konst(8769408198492930292u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd", k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd__nm_init) }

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
let mut t_14: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_19: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut v_23: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_29: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_30: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut r_33: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_34: Arc<String> = Arc::new(String::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut x_49: u8 = 0u8;
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut t_54: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_58: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_59: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_65: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_67: u8 = 0u8;
let mut t_68: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut r_69: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_70: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_71: u64 = 0u64;
let mut x_72: u64 = 0u64;
let mut t_73: u8 = 0u8;
let mut x_74: u8 = 0u8;
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_77: u64 = 0u64;
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Big = Big::default();
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: u8 = 0u8;
let mut r_83: u64 = 0u64;
let mut t_84: Big = Big::default();
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_92: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_93: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_94: u8 = 0u8;
let mut t_95: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<String> = Arc::new(String::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut t_107: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut x_109: u8 = 0u8;
let mut t_110: u64 = 0u64;
let mut t_111: u64 = 0u64;
let mut t_112: u64 = 0u64;
let mut t_113: u64 = 0u64;
let mut r_114: u64 = 0u64;
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_117: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_118: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_119: u8 = 0u8;
let mut t_120: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_121: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_122: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_123: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut r_124: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut r_125: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_126: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_127: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut x_128: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_129: Tstrata_storage_api_audit_chain_AuditAnchor = Tstrata_storage_api_audit_chain_AuditAnchor::__nm_zero();
let mut r_130: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut x_131: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_132: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_133: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_134: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut x_135: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_136: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_137: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_138: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_139: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_140: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_141: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_142: u64 = 0u64;
let mut t_143: u64 = 0u64;
let mut t_144: u64 = 0u64;
let mut v_145: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_146: u8 = 0u8;
t_2 = __nm_bofu((((cp_1.len() as u64)) as u128));
if (((__nm_blt(t_2.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_2.clone())))) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_3 = ((__nm_btos(t_2)) as u64);
t_4 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kecbbb3e9();
t_5 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_k2b5a175b();
t_6 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_3, f_1: 0u64, f_2: 0u64, f_3: t_4, f_4: t_5, f_5: 0u8 };
t_7 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kecbbb3e9();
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
t_14 = t_9.f_0.f_3.clone();
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
{ let __nm_s = t_10.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_9.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_15 = t_9.f_0.f_0.clone();
t_16 = t_9.f_0.f_1.clone();
t_17 = (t_16).wrapping_add(1u64);
if ((((t_17) < (t_16)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_18 = t_9.f_0.f_2.clone();
t_19 = t_9.f_0.f_3.clone();
t_20 = t_9.f_0.f_4.clone();
t_21 = t_9.f_0.f_5;
t_22 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_15, f_1: t_17, f_2: t_18, f_3: t_19, f_4: t_20, f_5: t_21 };
r_33 = Tstd_Tuple2_14e28803 { f_0: t_22, f_1: t_9.f_1 };
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_23 = __f0.clone();
t_24 = t_9.f_0.f_0.clone();
t_25 = t_9.f_0.f_1.clone();
t_26 = t_9.f_0.f_2.clone();
t_27 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd4c50359();
t_28 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: t_27 };
t_29 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_28)) };
t_30 = t_9.f_0.f_4.clone();
t_31 = t_9.f_0.f_5;
t_32 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_24, f_1: t_25, f_2: t_26, f_3: t_29, f_4: t_30, f_5: t_31 };
r_33 = Tstd_Tuple2_14e28803 { f_0: t_32, f_1: t_9.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_33;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_34 = __f0;
{ let __nm_s = t_9.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_35 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kbf30d880();
t_36 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd();
t_37 = k_std_unicode_encode_7dd1ca56(t_36);
t_38 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kb840950f();
t_39 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd();
t_40 = k_std_unicode_encode_7dd1ca56(t_39);
t_41 = k_strata_storage_api_json_AuditEntry_7008a706(t_10.f_1);
t_42 = k_strata_kernel_canon_canonical_json_57023ca2(t_41);
t_43 = __nm_cat(t_40, &*{t_42});
t_44 = __nm_cat(t_38, &*{t_43});
t_45 = __nm_cat(t_37, &*{t_44});
t_46 = __nm_cat(t_35, &*{t_45});
t_47 = k_std_str_bytes_33c0a508(t_46);
t_48 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_47);
x_49 = __nm_seq(&*{t_48}, &*{v_34.clone()});
if (x_49) != 0 {
t_50 = t_9.f_0.f_0.clone();
t_51 = t_9.f_0.f_1.clone();
t_52 = t_9.f_0.f_2.clone();
t_53 = (t_52).wrapping_add(1u64);
if ((((t_53) < (t_52)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_54 = t_9.f_0.f_3.clone();
t_55 = t_9.f_0.f_4.clone();
t_56 = t_9.f_0.f_5;
t_57 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_50, f_1: t_51, f_2: t_53, f_3: t_54, f_4: t_55, f_5: t_56 };
t_58 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: v_34 };
t_59 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_58)) };
r_69 = Tstd_Tuple2_14e28803 { f_0: t_57, f_1: t_59 };
} else {
t_60 = t_9.f_0.f_0.clone();
t_61 = t_9.f_0.f_1.clone();
t_62 = t_9.f_0.f_2.clone();
t_63 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_k382ec6ed();
t_64 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: t_63 };
t_65 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_64)) };
t_66 = t_9.f_0.f_4.clone();
t_67 = t_9.f_0.f_5;
t_68 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_60, f_1: t_61, f_2: t_62, f_3: t_65, f_4: t_66, f_5: t_67 };
r_69 = Tstd_Tuple2_14e28803 { f_0: t_68, f_1: t_9.f_1 };
}
r_124 = r_69;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_70 = __f0.clone();
t_71 = (v_70.f_0.clone()).wrapping_add(1u64);
if ((((t_71) < (v_70.f_0)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
x_72 = t_71;
t_73 = (((x_72) == (t_10.f_0.clone())) as u8);
x_74 = ((t_73) ^ (1u8));
if (x_74) != 0 {
t_75 = t_9.f_0.f_0.clone();
t_76 = t_9.f_0.f_1.clone();
t_77 = t_9.f_0.f_2.clone();
t_78 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_k945682e4();
t_79 = __nm_bofu(((x_72) as u128));
t_80 = __nm_bdec(t_79);
t_81 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kd943351d();
t_82 = (((0u64) < (t_10.f_0.clone())) as u8);
if (t_82) != 0 {
if ((((1u64) > (t_10.f_0.clone())) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 underflow"))});
} else {
}
r_83 = (t_10.f_0.clone()).wrapping_sub(1u64);
} else {
r_83 = 0u64;
}
t_84 = __nm_bofu(((r_83) as u128));
t_85 = __nm_bdec(t_84);
t_86 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_k1da2861b();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = __nm_cat(t_81, &*{t_87});
t_89 = __nm_cat(t_80, &*{t_88});
t_90 = __nm_cat(t_78, &*{t_89});
t_91 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: t_90 };
t_92 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_91)) };
t_93 = t_9.f_0.f_4.clone();
t_94 = t_9.f_0.f_5;
t_95 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_75, f_1: t_76, f_2: t_77, f_3: t_92, f_4: t_93, f_5: t_94 };
r_123 = Tstd_Tuple2_14e28803 { f_0: t_95, f_1: t_9.f_1 };
} else {
t_96 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kbf30d880();
t_97 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd();
t_98 = k_std_unicode_encode_7dd1ca56(t_97);
t_99 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kffeff7bd();
t_100 = k_std_unicode_encode_7dd1ca56(t_99);
t_101 = k_strata_storage_api_json_AuditEntry_7008a706(t_10.f_1);
t_102 = k_strata_kernel_canon_canonical_json_57023ca2(t_101);
t_103 = __nm_cat(t_100, &*{t_102});
t_104 = __nm_cat(v_70.f_1, &*{t_103});
t_105 = __nm_cat(t_98, &*{t_104});
t_106 = __nm_cat(t_96, &*{t_105});
t_107 = k_std_str_bytes_33c0a508(t_106);
t_108 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_107);
x_109 = __nm_seq(&*{t_108}, &*{v_34.clone()});
t_110 = t_9.f_0.f_0.clone();
t_111 = t_9.f_0.f_1.clone();
if (x_109) != 0 {
t_112 = t_9.f_0.f_2.clone();
t_113 = (t_112).wrapping_add(1u64);
if ((((t_113) < (t_112)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
r_114 = t_113;
} else {
r_114 = t_9.f_0.f_2.clone();
}
if (x_109) != 0 {
r_117 = t_9.f_0.f_3.clone();
} else {
t_115 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_k382ec6ed();
t_116 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0.clone(), f_1: t_115 };
r_117 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_116)) };
}
t_118 = t_9.f_0.f_4.clone();
t_119 = t_9.f_0.f_5;
t_120 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_110, f_1: t_111, f_2: r_114, f_3: r_117, f_4: t_118, f_5: t_119 };
if (x_109) != 0 {
t_121 = Tstd_Tuple2_c305c835 { f_0: t_10.f_0, f_1: v_34 };
r_122 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_121)) };
} else {
r_122 = t_9.f_1;
}
r_123 = Tstd_Tuple2_14e28803 { f_0: t_120, f_1: r_122 };
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
}
_ => {
__nm_trap();
}
}
}
r_127 = r_125;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_126 = __f0;
r_127 = t_9;
}
_ => {
__nm_trap();
}
}
}
t_9 = r_127;
t_11 = (t_11).wrapping_add(1u64);
}
x_128 = t_9;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d7b0abf::C0 => {
r_130 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kecbbb3e9();
}
__nm_Tstd_Option_4d7b0abf::C1(__f0) => {
v_129 = __f0;
r_130 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u(cp_1, v_129);
}
_ => {
__nm_trap();
}
}
}
x_131 = r_130;
t_132 = x_128.f_0.f_3.clone();
{ let __nm_s = t_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_134 = x_131.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_133 = __f0;
r_134 = x_128.f_0.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
x_135 = r_134;
t_136 = x_128.f_0.f_3.clone();
{ let __nm_s = t_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
{ let __nm_s = x_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_138 = x_128.f_0.f_4.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_137 = __f0;
r_138 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_kef668b54();
}
_ => {
__nm_trap();
}
}
}
r_140 = r_138;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_139 = __f0;
r_140 = x_128.f_0.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_141 = r_140;
t_142 = x_128.f_0.f_0.clone();
t_143 = x_128.f_0.f_1.clone();
t_144 = x_128.f_0.f_2;
{ let __nm_s = x_135.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_146 = 1u8;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_145 = __f0.clone();
r_146 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_142, f_1: t_143, f_2: t_144, f_3: x_135, f_4: x_141, f_5: r_146 };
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
let mut t_12: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_17: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut v_21: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_27: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut r_31: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_32: Arc<String> = Arc::new(String::new());
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut x_47: u8 = 0u8;
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_52: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_54: u8 = 0u8;
let mut t_55: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_56: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_57: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_58: u64 = 0u64;
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_63: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_65: u8 = 0u8;
let mut t_66: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut r_67: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_68: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_69: u64 = 0u64;
let mut x_70: u64 = 0u64;
let mut t_71: u8 = 0u8;
let mut x_72: u8 = 0u8;
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: Big = Big::default();
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: u8 = 0u8;
let mut r_81: u64 = 0u64;
let mut t_82: Big = Big::default();
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut t_87: Arc<String> = Arc::new(String::new());
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_90: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_91: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_92: u8 = 0u8;
let mut t_93: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_96: Arc<String> = Arc::new(String::new());
let mut t_97: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_98: Arc<String> = Arc::new(String::new());
let mut t_99: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_100: Arc<String> = Arc::new(String::new());
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Arc<String> = Arc::new(String::new());
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_106: Arc<String> = Arc::new(String::new());
let mut x_107: u8 = 0u8;
let mut t_108: u64 = 0u64;
let mut t_109: u64 = 0u64;
let mut t_110: u64 = 0u64;
let mut t_111: u64 = 0u64;
let mut r_112: u64 = 0u64;
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_115: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_116: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_117: u8 = 0u8;
let mut t_118: Tstrata_storage_api_audit_chain_AuditChainReport = Tstrata_storage_api_audit_chain_AuditChainReport::__nm_zero();
let mut t_119: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_120: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut r_121: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut r_122: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut r_123: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_124: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_125: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut x_126: Tstd_Tuple2_14e28803 = Tstd_Tuple2_14e28803::__nm_zero();
let mut v_127: Tstrata_storage_api_audit_chain_AuditAnchor = Tstrata_storage_api_audit_chain_AuditAnchor::__nm_zero();
let mut r_128: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut x_129: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_130: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_131: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_132: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut x_133: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut t_134: Tstd_Option_f6b598a7 = Tstd_Option_f6b598a7::__nm_zero();
let mut v_135: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_136: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_137: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_138: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_139: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_140: u64 = 0u64;
let mut t_141: u64 = 0u64;
let mut t_142: u64 = 0u64;
let mut v_143: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_144: u8 = 0u8;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_0.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_0.clone())))) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 out of range"))});
} else {
}
t_1 = ((__nm_btos(t_0)) as u64);
t_2 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k2c34b5ef();
t_3 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k57a269ca();
t_4 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_1, f_1: 0u64, f_2: 0u64, f_3: t_2, f_4: t_3, f_5: 0u8 };
t_5 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k2c34b5ef();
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
t_12 = t_7.f_0.f_3.clone();
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
{ let __nm_s = t_8.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_7.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_13 = t_7.f_0.f_0.clone();
t_14 = t_7.f_0.f_1.clone();
t_15 = (t_14).wrapping_add(1u64);
if ((((t_15) < (t_14)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_16 = t_7.f_0.f_2.clone();
t_17 = t_7.f_0.f_3.clone();
t_18 = t_7.f_0.f_4.clone();
t_19 = t_7.f_0.f_5;
t_20 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_13, f_1: t_15, f_2: t_16, f_3: t_17, f_4: t_18, f_5: t_19 };
r_31 = Tstd_Tuple2_14e28803 { f_0: t_20, f_1: t_7.f_1 };
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_21 = __f0.clone();
t_22 = t_7.f_0.f_0.clone();
t_23 = t_7.f_0.f_1.clone();
t_24 = t_7.f_0.f_2.clone();
t_25 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k532fbad8();
t_26 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: t_25 };
t_27 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_26)) };
t_28 = t_7.f_0.f_4.clone();
t_29 = t_7.f_0.f_5;
t_30 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_22, f_1: t_23, f_2: t_24, f_3: t_27, f_4: t_28, f_5: t_29 };
r_31 = Tstd_Tuple2_14e28803 { f_0: t_30, f_1: t_7.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_123 = r_31;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_32 = __f0;
{ let __nm_s = t_7.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
t_33 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_ka61b3346();
t_34 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a();
t_35 = k_std_unicode_encode_7dd1ca56(t_34);
t_36 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k1da80c1a();
t_37 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a();
t_38 = k_std_unicode_encode_7dd1ca56(t_37);
t_39 = k_strata_storage_api_json_AuditEntry_7008a706(t_8.f_1);
t_40 = k_strata_kernel_canon_canonical_json_57023ca2(t_39);
t_41 = __nm_cat(t_38, &*{t_40});
t_42 = __nm_cat(t_36, &*{t_41});
t_43 = __nm_cat(t_35, &*{t_42});
t_44 = __nm_cat(t_33, &*{t_43});
t_45 = k_std_str_bytes_33c0a508(t_44);
t_46 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_45);
x_47 = __nm_seq(&*{t_46}, &*{v_32.clone()});
if (x_47) != 0 {
t_48 = t_7.f_0.f_0.clone();
t_49 = t_7.f_0.f_1.clone();
t_50 = t_7.f_0.f_2.clone();
t_51 = (t_50).wrapping_add(1u64);
if ((((t_51) < (t_50)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_52 = t_7.f_0.f_3.clone();
t_53 = t_7.f_0.f_4.clone();
t_54 = t_7.f_0.f_5;
t_55 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_48, f_1: t_49, f_2: t_51, f_3: t_52, f_4: t_53, f_5: t_54 };
t_56 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: v_32 };
t_57 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_56)) };
r_67 = Tstd_Tuple2_14e28803 { f_0: t_55, f_1: t_57 };
} else {
t_58 = t_7.f_0.f_0.clone();
t_59 = t_7.f_0.f_1.clone();
t_60 = t_7.f_0.f_2.clone();
t_61 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k96a41634();
t_62 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: t_61 };
t_63 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_62)) };
t_64 = t_7.f_0.f_4.clone();
t_65 = t_7.f_0.f_5;
t_66 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_58, f_1: t_59, f_2: t_60, f_3: t_63, f_4: t_64, f_5: t_65 };
r_67 = Tstd_Tuple2_14e28803 { f_0: t_66, f_1: t_7.f_1 };
}
r_122 = r_67;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_68 = __f0.clone();
t_69 = (v_68.f_0.clone()).wrapping_add(1u64);
if ((((t_69) < (v_68.f_0)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
x_70 = t_69;
t_71 = (((x_70) == (t_8.f_0.clone())) as u8);
x_72 = ((t_71) ^ (1u8));
if (x_72) != 0 {
t_73 = t_7.f_0.f_0.clone();
t_74 = t_7.f_0.f_1.clone();
t_75 = t_7.f_0.f_2.clone();
t_76 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kf5611155();
t_77 = __nm_bofu(((x_70) as u128));
t_78 = __nm_bdec(t_77);
t_79 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k39071a14();
t_80 = (((0u64) < (t_8.f_0.clone())) as u8);
if (t_80) != 0 {
if ((((1u64) > (t_8.f_0.clone())) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 underflow"))});
} else {
}
r_81 = (t_8.f_0.clone()).wrapping_sub(1u64);
} else {
r_81 = 0u64;
}
t_82 = __nm_bofu(((r_81) as u128));
t_83 = __nm_bdec(t_82);
t_84 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kc265c8d3();
t_85 = __nm_cat(t_83, &*{t_84});
t_86 = __nm_cat(t_79, &*{t_85});
t_87 = __nm_cat(t_78, &*{t_86});
t_88 = __nm_cat(t_76, &*{t_87});
t_89 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: t_88 };
t_90 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_89)) };
t_91 = t_7.f_0.f_4.clone();
t_92 = t_7.f_0.f_5;
t_93 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_73, f_1: t_74, f_2: t_75, f_3: t_90, f_4: t_91, f_5: t_92 };
r_121 = Tstd_Tuple2_14e28803 { f_0: t_93, f_1: t_7.f_1 };
} else {
t_94 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_ka61b3346();
t_95 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a();
t_96 = k_std_unicode_encode_7dd1ca56(t_95);
t_97 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a();
t_98 = k_std_unicode_encode_7dd1ca56(t_97);
t_99 = k_strata_storage_api_json_AuditEntry_7008a706(t_8.f_1);
t_100 = k_strata_kernel_canon_canonical_json_57023ca2(t_99);
t_101 = __nm_cat(t_98, &*{t_100});
t_102 = __nm_cat(v_68.f_1, &*{t_101});
t_103 = __nm_cat(t_96, &*{t_102});
t_104 = __nm_cat(t_94, &*{t_103});
t_105 = k_std_str_bytes_33c0a508(t_104);
t_106 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_105);
x_107 = __nm_seq(&*{t_106}, &*{v_32.clone()});
t_108 = t_7.f_0.f_0.clone();
t_109 = t_7.f_0.f_1.clone();
if (x_107) != 0 {
t_110 = t_7.f_0.f_2.clone();
t_111 = (t_110).wrapping_add(1u64);
if ((((t_111) < (t_110)) as u8)) != 0 {
__nm_fail("strata.storage_api.audit_chain.verify_audit_chain", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
r_112 = t_111;
} else {
r_112 = t_7.f_0.f_2.clone();
}
if (x_107) != 0 {
r_115 = t_7.f_0.f_3.clone();
} else {
t_113 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k96a41634();
t_114 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0.clone(), f_1: t_113 };
r_115 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_114)) };
}
t_116 = t_7.f_0.f_4.clone();
t_117 = t_7.f_0.f_5;
t_118 = Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_108, f_1: t_109, f_2: r_112, f_3: r_115, f_4: t_116, f_5: t_117 };
if (x_107) != 0 {
t_119 = Tstd_Tuple2_c305c835 { f_0: t_8.f_0, f_1: v_32 };
r_120 = Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C1(t_119)) };
} else {
r_120 = t_7.f_1;
}
r_121 = Tstd_Tuple2_14e28803 { f_0: t_118, f_1: r_120 };
}
r_122 = r_121;
}
_ => {
__nm_trap();
}
}
}
r_123 = r_122;
}
_ => {
__nm_trap();
}
}
}
r_125 = r_123;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_124 = __f0;
r_125 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_125;
t_9 = (t_9).wrapping_add(1u64);
}
x_126 = t_7;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4d7b0abf::C0 => {
r_128 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k2c34b5ef();
}
__nm_Tstd_Option_4d7b0abf::C1(__f0) => {
v_127 = __f0;
r_128 = k_strata_storage_api_audit_chain_anchor_br_1514d483_u(a0, v_127);
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
t_130 = x_126.f_0.f_3.clone();
{ let __nm_s = t_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_132 = x_129.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_131 = __f0;
r_132 = x_126.f_0.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
x_133 = r_132;
t_134 = x_126.f_0.f_3.clone();
{ let __nm_s = t_134;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
{ let __nm_s = x_129;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f6b598a7::C0 => {
r_136 = x_126.f_0.f_4.clone();
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_135 = __f0;
r_136 = k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4();
}
_ => {
__nm_trap();
}
}
}
r_138 = r_136;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_137 = __f0;
r_138 = x_126.f_0.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_139 = r_138;
t_140 = x_126.f_0.f_0.clone();
t_141 = x_126.f_0.f_1.clone();
t_142 = x_126.f_0.f_2;
{ let __nm_s = x_133.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f6b598a7::C0 => {
r_144 = 1u8;
}
__nm_Tstd_Option_f6b598a7::C1(__f0) => {
v_143 = __f0.clone();
r_144 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_storage_api_audit_chain_AuditChainReport { f_0: t_140, f_1: t_141, f_2: t_142, f_3: x_133, f_4: x_139, f_5: r_144 };
}

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k1da80c1a__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k1da80c1a() -> Arc<String> { __nm_konst(459540882532735189u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k1da80c1a", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k1da80c1a__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k2c34b5ef__nm_init() -> Tstd_Option_f6b598a7 {
return Tstd_Option_f6b598a7 { v: Arc::new(__nm_Tstd_Option_f6b598a7::C0) };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k2c34b5ef() -> Tstd_Option_f6b598a7 { __nm_konst(4777794510721776743u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k2c34b5ef", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k2c34b5ef__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k39071a14__nm_init() -> Arc<String> {
return Arc::new(String::from(" to "));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k39071a14() -> Arc<String> { __nm_konst(12454874388771004955u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k39071a14", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k39071a14__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k532fbad8__nm_init() -> Arc<String> {
return Arc::new(String::from("a line without a chain value follows chained lines"));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k532fbad8() -> Arc<String> { __nm_konst(5401464510754570377u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k532fbad8", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k532fbad8__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.storage_api.audit_chain.verify_audit_chain", &mut __t, __v); __t };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a() -> Arc<Vec<Big>> { __nm_konst(17579516876530098537u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k5368e20a__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k57a269ca__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k57a269ca() -> Tstd_Option_ac72a09a { __nm_konst(3786413187886050621u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k57a269ca", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k57a269ca__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::new(String::from("AnchorMismatch")))) };
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4() -> Tstd_Option_ac72a09a { __nm_konst(17307943598345717502u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k88ff8ef4__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k96a41634__nm_init() -> Arc<String> {
return Arc::new(String::from("the line does not hash to its chain value: it, or the line before it, was altered or removed"));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k96a41634() -> Arc<String> { __nm_konst(5672986246650075258u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k96a41634", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_k96a41634__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_ka61b3346__nm_init() -> Arc<String> {
return Arc::new(String::from("strata/audit-chain/v1"));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_ka61b3346() -> Arc<String> { __nm_konst(9909122846868431277u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_ka61b3346", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_ka61b3346__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kc265c8d3__nm_init() -> Arc<String> {
return Arc::new(String::from(" are missing"));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kc265c8d3() -> Arc<String> { __nm_konst(16825085019396099971u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kc265c8d3", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kc265c8d3__nm_init) }

fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kf5611155__nm_init() -> Arc<String> {
return Arc::new(String::from("lines "));
}

pub fn k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kf5611155() -> Arc<String> { __nm_konst(18129668686210473502u64, "k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kf5611155", k_strata_storage_api_audit_chain_verify_au_e7502a5f_u_kf5611155__nm_init) }

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Tstd_Option_bb81b09c, mut a4: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut x_0: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut v_1: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut v_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_7: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_8: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_9: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_11: Tstd_Tuple2_4db8d1a6 = Tstd_Tuple2_4db8d1a6::__nm_zero();
let mut r_12: Tstd_Tuple2_4db8d1a6 = Tstd_Tuple2_4db8d1a6::__nm_zero();
x_0 = k_strata_kernel_read_read_with_stats_08389071_u(a0.clone(), a1.clone(), a2.clone(), a3.clone());
{ let __nm_s = x_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_65680078::C0(__f0) => {
v_1 = __f0.clone();
r_12 = Tstd_Tuple2_4db8d1a6 { f_0: x_0, f_1: a4 };
}
__nm_Tstrata_types_Result_65680078::C1(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_storage_api_covering_read_asking__33d0a9c5_u_k21c10000();
t_4 = k_strata_types_ErrorKind_eq_2f326402_u(v_2.f_0, t_3);
if (t_4) != 0 {
t_5 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u(a0, a1, a2, a3);
t_6 = k_std_array_concat_9cd32787_u(a4, t_5);
{ let __nm_s = v_2.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
r_9 = k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a();
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_7 = __f0;
t_8 = k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a();
r_9 = { let mut __t = t_8; let __v = v_7; __nm_push("strata.storage_api.covering.read_asking_with_stats", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_10 = k_std_array_concat_9cd32787_u(t_6, r_9);
r_11 = Tstd_Tuple2_4db8d1a6 { f_0: x_0, f_1: t_10 };
} else {
r_11 = Tstd_Tuple2_4db8d1a6 { f_0: x_0, f_1: a4 };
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

fn k_strata_storage_api_covering_read_asking__33d0a9c5_u_k21c10000__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_u_k21c10000() -> Tstrata_types_ErrorKind { __nm_konst(9329611603916974655u64, "k_strata_storage_api_covering_read_asking__33d0a9c5_u_k21c10000", k_strata_storage_api_covering_read_asking__33d0a9c5_u_k21c10000__nm_init) }

fn k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a() -> Arc<Vec<Tstrata_types_StateNeed>> { __nm_konst(12192643223357252928u64, "k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a", k_strata_storage_api_covering_read_asking__33d0a9c5_u_kf0aeba3a__nm_init) }

pub fn k_strata_storage_api_covering_read_asking_b5dea699(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>> { k_strata_storage_api_covering_read_asking_b5dea699_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>>) };
}

fn k_strata_storage_api_covering_read_asking_b5dea699_kba89720a__nm_init() -> Tstd_Option_bb81b09c {
return Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_kba89720a() -> Tstd_Option_bb81b09c { __nm_konst(3155896051565610238u64, "k_strata_storage_api_covering_read_asking_b5dea699_kba89720a", k_strata_storage_api_covering_read_asking_b5dea699_kba89720a__nm_init) }

pub fn k_strata_storage_api_covering_read_asking_b5dea699_l_0(mut cp_9: Tstrata_types_State, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6> { k_strata_storage_api_covering_read_asking_b5dea699_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_l_1(mut cp_7: Tstrata_types_State, mut cp_8: Tstrata_types_ReadRequest, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6> {
return { let __c0 = cp_7; let __c1 = cp_8; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_StateNeed>>| -> Tstd_Tuple2_4db8d1a6 { k_strata_storage_api_covering_read_asking_b5dea699_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_l_2(mut cp_3: Tstrata_types_State, mut cp_4: Tstrata_types_ReadRequest, mut cp_5: Tstrata_types_Context, mut a0: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut t_6: Tstd_Option_bb81b09c = Tstd_Option_bb81b09c::__nm_zero();
t_6 = k_strata_storage_api_covering_read_asking_b5dea699_kba89720a();
return k_strata_storage_api_covering_read_asking__33d0a9c5_u(cp_3, cp_4, cp_5, t_6, a0);
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_ReadRequest, mut a2: Tstrata_types_Context, mut a3: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut t_0: Tstd_Option_bb81b09c = Tstd_Option_bb81b09c::__nm_zero();
t_0 = k_strata_storage_api_covering_read_asking_b5dea699_u_kb9aa57fa();
return k_strata_storage_api_covering_read_asking__33d0a9c5_u(a0, a1, a2, t_0, a3);
}

fn k_strata_storage_api_covering_read_asking_b5dea699_u_kb9aa57fa__nm_init() -> Tstd_Option_bb81b09c {
return Tstd_Option_bb81b09c { v: Arc::new(__nm_Tstd_Option_bb81b09c::C0) };
}

pub fn k_strata_storage_api_covering_read_asking_b5dea699_u_kb9aa57fa() -> Tstd_Option_bb81b09c { __nm_konst(13405815671538479389u64, "k_strata_storage_api_covering_read_asking_b5dea699_u_kb9aa57fa", k_strata_storage_api_covering_read_asking_b5dea699_u_kb9aa57fa__nm_init) }

pub fn k_strata_storage_api_generation_Generation_cf74b15c(mut a0: Tstrata_storage_api_generation_Generation) -> Arc<String> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_16: Arc<dyn Fn(Big) -> Big> = (Arc::new(|_p0: Big| -> Big { __nm_trap() }) as Arc<dyn Fn(Big) -> Big>);
let mut t_17: Arc<Vec<Big>> = Arc::new(Vec::new());
x_0 = __nm_bofu(((a0.f_0) as u128));
t_1 = Big::S(32i64);
t_16 = { let __c0 = x_0; (Arc::new(move |_a0: Big| -> Big { k_strata_storage_api_generation_Generation_cf74b15c_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> Big>) };
t_17 = k_std_array_tabulate_29d1614a_u(t_1, t_16);
return k_std_unicode_encode_7dd1ca56(t_17);
}

pub fn k_strata_storage_api_generation_Generation_cf74b15c_l_2(mut cp_3: Big, mut a0: Big) -> Big {
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut x_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut r_15: Big = Big::default();
t_4 = Big::S(16i64);
t_5 = Big::S(31i64);
t_6 = __nm_bsub(t_5, a0);
t_7 = k_std_int_pow_4110ee14_u(t_4, t_6);
x_8 = k_std_int_div_floor_d732bf73_u(cp_3, t_7);
t_9 = Big::S(16i64);
x_10 = k_std_int_mod_floor_9270e5cf_u(x_8, t_9);
t_11 = Big::S(10i64);
t_12 = __nm_blt(x_10.clone(), t_11);
if (t_12) != 0 {
t_13 = Big::S(48i64);
r_15 = __nm_badd(x_10, t_13);
} else {
t_14 = Big::S(87i64);
r_15 = __nm_badd(x_10, t_14);
}
return r_15;
}

pub fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1(mut a0: Tstrata_storage_api_jobs_ExceptionKind) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_jobs_ExceptionKind::C0 => {
r_0 = k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kfd2f93c2();
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C1 => {
r_0 = k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_k9bf5706a();
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C2 => {
r_0 = k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kcf63bd35();
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C3 => {
r_0 = k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kd15dc43f();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_k9bf5706a__nm_init() -> Arc<String> {
return Arc::new(String::from("held"));
}

pub fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_k9bf5706a() -> Arc<String> { __nm_konst(71908038711769827u64, "k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_k9bf5706a", k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_k9bf5706a__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kcf63bd35__nm_init() -> Arc<String> {
return Arc::new(String::from("parked"));
}

pub fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kcf63bd35() -> Arc<String> { __nm_konst(18371690671477650958u64, "k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kcf63bd35", k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kcf63bd35__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kd15dc43f__nm_init() -> Arc<String> {
return Arc::new(String::from("dead-lettered"));
}

pub fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kd15dc43f() -> Arc<String> { __nm_konst(13606313086660053862u64, "k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kd15dc43f", k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kd15dc43f__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kfd2f93c2__nm_init() -> Arc<String> {
return Arc::new(String::from("declined"));
}

pub fn k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kfd2f93c2() -> Arc<String> { __nm_konst(15919602310509304371u64, "k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kfd2f93c2", k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1_kfd2f93c2__nm_init) }

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19(mut a0: Arc<String>) -> Tstd_Option_1758e262 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut r_8: Tstd_Option_1758e262 = Tstd_Option_1758e262::__nm_zero();
let mut r_9: Tstd_Option_1758e262 = Tstd_Option_1758e262::__nm_zero();
let mut r_10: Tstd_Option_1758e262 = Tstd_Option_1758e262::__nm_zero();
let mut r_11: Tstd_Option_1758e262 = Tstd_Option_1758e262::__nm_zero();
t_0 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k077b74ab();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_11 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027();
} else {
t_2 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf91540c0();
t_3 = __nm_seq(&*{a0.clone()}, &*{t_2});
if (t_3) != 0 {
r_10 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302();
} else {
t_4 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kd1a5fa67();
t_5 = __nm_seq(&*{a0.clone()}, &*{t_4});
if (t_5) != 0 {
r_9 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26();
} else {
t_6 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k9be3fde2();
t_7 = __nm_seq(&*{a0}, &*{t_6});
if (t_7) != 0 {
r_8 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082();
} else {
r_8 = k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k73dcd055();
}
r_9 = r_8;
}
r_10 = r_9;
}
r_11 = r_10;
}
return r_11;
}

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082__nm_init() -> Tstd_Option_1758e262 {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
t_0 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C3) };
return Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082() -> Tstd_Option_1758e262 { __nm_konst(1847974042224290479u64, "k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082", k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k0672a082__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k077b74ab__nm_init() -> Arc<String> {
return Arc::new(String::from("declined"));
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k077b74ab() -> Arc<String> { __nm_konst(6959046469785488017u64, "k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k077b74ab", k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k077b74ab__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26__nm_init() -> Tstd_Option_1758e262 {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
t_0 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C2) };
return Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26() -> Tstd_Option_1758e262 { __nm_konst(14724131278592876360u64, "k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26", k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k2fb31c26__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k73dcd055__nm_init() -> Tstd_Option_1758e262 {
return Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C0) };
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k73dcd055() -> Tstd_Option_1758e262 { __nm_konst(11423453983783289407u64, "k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k73dcd055", k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k73dcd055__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k9be3fde2__nm_init() -> Arc<String> {
return Arc::new(String::from("dead-lettered"));
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k9be3fde2() -> Arc<String> { __nm_konst(16615185264125231213u64, "k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k9be3fde2", k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_k9be3fde2__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kd1a5fa67__nm_init() -> Arc<String> {
return Arc::new(String::from("parked"));
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kd1a5fa67() -> Arc<String> { __nm_konst(1413119099292478100u64, "k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kd1a5fa67", k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kd1a5fa67__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302__nm_init() -> Tstd_Option_1758e262 {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
t_0 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C1) };
return Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302() -> Tstd_Option_1758e262 { __nm_konst(13244630713252959885u64, "k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302", k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kde334302__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027__nm_init() -> Tstd_Option_1758e262 {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
t_0 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C0) };
return Tstd_Option_1758e262 { v: Arc::new(__nm_Tstd_Option_1758e262::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027() -> Tstd_Option_1758e262 { __nm_konst(10664721750094405443u64, "k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027", k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf1a4a027__nm_init) }

fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf91540c0__nm_init() -> Arc<String> {
return Arc::new(String::from("held"));
}

pub fn k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf91540c0() -> Arc<String> { __nm_konst(12026053369814760040u64, "k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf91540c0", k_strata_storage_api_jobs_ExceptionKind_pa_ffb13f19_kf91540c0__nm_init) }

pub fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9(mut a0: Tstrata_storage_api_jobs_JobState) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_jobs_JobState::C0 => {
r_0 = k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k99396bd4();
}
__nm_Tstrata_storage_api_jobs_JobState::C1 => {
r_0 = k_strata_storage_api_jobs_JobState_as_str_9bd116a9_ka996a634();
}
__nm_Tstrata_storage_api_jobs_JobState::C2 => {
r_0 = k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kcd07dd0f();
}
__nm_Tstrata_storage_api_jobs_JobState::C3 => {
r_0 = k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kba3d3437();
}
__nm_Tstrata_storage_api_jobs_JobState::C4 => {
r_0 = k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k1c2247ac();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k1c2247ac__nm_init() -> Arc<String> {
return Arc::new(String::from("cancelled"));
}

pub fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k1c2247ac() -> Arc<String> { __nm_konst(17148405389111339331u64, "k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k1c2247ac", k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k1c2247ac__nm_init) }

fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k99396bd4__nm_init() -> Arc<String> {
return Arc::new(String::from("waiting"));
}

pub fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k99396bd4() -> Arc<String> { __nm_konst(12234646772259758960u64, "k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k99396bd4", k_strata_storage_api_jobs_JobState_as_str_9bd116a9_k99396bd4__nm_init) }

fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_ka996a634__nm_init() -> Arc<String> {
return Arc::new(String::from("leased"));
}

pub fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_ka996a634() -> Arc<String> { __nm_konst(14749477830006789244u64, "k_strata_storage_api_jobs_JobState_as_str_9bd116a9_ka996a634", k_strata_storage_api_jobs_JobState_as_str_9bd116a9_ka996a634__nm_init) }

fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kba3d3437__nm_init() -> Arc<String> {
return Arc::new(String::from("failed"));
}

pub fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kba3d3437() -> Arc<String> { __nm_konst(10555860682579883661u64, "k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kba3d3437", k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kba3d3437__nm_init) }

fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kcd07dd0f__nm_init() -> Arc<String> {
return Arc::new(String::from("completed"));
}

pub fn k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kcd07dd0f() -> Arc<String> { __nm_konst(17377866155637857506u64, "k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kcd07dd0f", k_strata_storage_api_jobs_JobState_as_str_9bd116a9_kcd07dd0f__nm_init) }

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f(mut a0: Arc<String>) -> Tstd_Option_05a0cbd6 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut r_10: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
let mut r_11: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
let mut r_12: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
let mut r_13: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
let mut r_14: Tstd_Option_05a0cbd6 = Tstd_Option_05a0cbd6::__nm_zero();
t_0 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k7831ea0b();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_14 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec();
} else {
t_2 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_ke61270ba();
t_3 = __nm_seq(&*{a0.clone()}, &*{t_2});
if (t_3) != 0 {
r_13 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698();
} else {
t_4 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_kadf99fef();
t_5 = __nm_seq(&*{a0.clone()}, &*{t_4});
if (t_5) != 0 {
r_12 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144();
} else {
t_6 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k8d60f6e2();
t_7 = __nm_seq(&*{a0.clone()}, &*{t_6});
if (t_7) != 0 {
r_11 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65();
} else {
t_8 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_ka22e8186();
t_9 = __nm_seq(&*{a0}, &*{t_8});
if (t_9) != 0 {
r_10 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b();
} else {
r_10 = k_strata_storage_api_jobs_JobState_parse_d45ed91f_k67f69747();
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

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C3) };
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65() -> Tstd_Option_05a0cbd6 { __nm_konst(16324965818587824621u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65", k_strata_storage_api_jobs_JobState_parse_d45ed91f_k2c56dc65__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec() -> Tstd_Option_05a0cbd6 { __nm_konst(1294996526435695532u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec", k_strata_storage_api_jobs_JobState_parse_d45ed91f_k36eec6ec__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698() -> Tstd_Option_05a0cbd6 { __nm_konst(18387510829733859463u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698", k_strata_storage_api_jobs_JobState_parse_d45ed91f_k3ec21698__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C2) };
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144() -> Tstd_Option_05a0cbd6 { __nm_konst(9211508847149215711u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144", k_strata_storage_api_jobs_JobState_parse_d45ed91f_k52db2144__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k67f69747__nm_init() -> Tstd_Option_05a0cbd6 {
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C0) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k67f69747() -> Tstd_Option_05a0cbd6 { __nm_konst(11740626605384072157u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_k67f69747", k_strata_storage_api_jobs_JobState_parse_d45ed91f_k67f69747__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k7831ea0b__nm_init() -> Arc<String> {
return Arc::new(String::from("waiting"));
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k7831ea0b() -> Arc<String> { __nm_konst(16006557364010335865u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_k7831ea0b", k_strata_storage_api_jobs_JobState_parse_d45ed91f_k7831ea0b__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k8d60f6e2__nm_init() -> Arc<String> {
return Arc::new(String::from("failed"));
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k8d60f6e2() -> Arc<String> { __nm_konst(1791653873238045009u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_k8d60f6e2", k_strata_storage_api_jobs_JobState_parse_d45ed91f_k8d60f6e2__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b__nm_init() -> Tstd_Option_05a0cbd6 {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C4) };
return Tstd_Option_05a0cbd6 { v: Arc::new(__nm_Tstd_Option_05a0cbd6::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b() -> Tstd_Option_05a0cbd6 { __nm_konst(11137158857457972675u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b", k_strata_storage_api_jobs_JobState_parse_d45ed91f_k979cf59b__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_ka22e8186__nm_init() -> Arc<String> {
return Arc::new(String::from("cancelled"));
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_ka22e8186() -> Arc<String> { __nm_konst(2258470746399183455u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_ka22e8186", k_strata_storage_api_jobs_JobState_parse_d45ed91f_ka22e8186__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_kadf99fef__nm_init() -> Arc<String> {
return Arc::new(String::from("completed"));
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_kadf99fef() -> Arc<String> { __nm_konst(1460748351942435886u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_kadf99fef", k_strata_storage_api_jobs_JobState_parse_d45ed91f_kadf99fef__nm_init) }

fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_ke61270ba__nm_init() -> Arc<String> {
return Arc::new(String::from("leased"));
}

pub fn k_strata_storage_api_jobs_JobState_parse_d45ed91f_ke61270ba() -> Arc<String> { __nm_konst(13167140208989717674u64, "k_strata_storage_api_jobs_JobState_parse_d45ed91f_ke61270ba", k_strata_storage_api_jobs_JobState_parse_d45ed91f_ke61270ba__nm_init) }

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433(mut a0: Tstrata_storage_api_jobs_RunState) -> Arc<String> {
let mut r_0: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_jobs_RunState::C0 => {
r_0 = k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb03e6cea();
}
__nm_Tstrata_storage_api_jobs_RunState::C1 => {
r_0 = k_strata_storage_api_jobs_RunState_as_str_44d1b433_k13e0df18();
}
__nm_Tstrata_storage_api_jobs_RunState::C2 => {
r_0 = k_strata_storage_api_jobs_RunState_as_str_44d1b433_k5cb3a564();
}
__nm_Tstrata_storage_api_jobs_RunState::C3 => {
r_0 = k_strata_storage_api_jobs_RunState_as_str_44d1b433_k11dd0d85();
}
__nm_Tstrata_storage_api_jobs_RunState::C4 => {
r_0 = k_strata_storage_api_jobs_RunState_as_str_44d1b433_ke3022de3();
}
__nm_Tstrata_storage_api_jobs_RunState::C5 => {
r_0 = k_strata_storage_api_jobs_RunState_as_str_44d1b433_k0cb7c83f();
}
__nm_Tstrata_storage_api_jobs_RunState::C6 => {
r_0 = k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb279c742();
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_k0cb7c83f__nm_init() -> Arc<String> {
return Arc::new(String::from("failed"));
}

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_k0cb7c83f() -> Arc<String> { __nm_konst(15295660286473698004u64, "k_strata_storage_api_jobs_RunState_as_str_44d1b433_k0cb7c83f", k_strata_storage_api_jobs_RunState_as_str_44d1b433_k0cb7c83f__nm_init) }

fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_k11dd0d85__nm_init() -> Arc<String> {
return Arc::new(String::from("compensating"));
}

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_k11dd0d85() -> Arc<String> { __nm_konst(12278326866864368202u64, "k_strata_storage_api_jobs_RunState_as_str_44d1b433_k11dd0d85", k_strata_storage_api_jobs_RunState_as_str_44d1b433_k11dd0d85__nm_init) }

fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_k13e0df18__nm_init() -> Arc<String> {
return Arc::new(String::from("waiting"));
}

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_k13e0df18() -> Arc<String> { __nm_konst(10922848707040112098u64, "k_strata_storage_api_jobs_RunState_as_str_44d1b433_k13e0df18", k_strata_storage_api_jobs_RunState_as_str_44d1b433_k13e0df18__nm_init) }

fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_k5cb3a564__nm_init() -> Arc<String> {
return Arc::new(String::from("awaiting-approval"));
}

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_k5cb3a564() -> Arc<String> { __nm_konst(15192214570833131051u64, "k_strata_storage_api_jobs_RunState_as_str_44d1b433_k5cb3a564", k_strata_storage_api_jobs_RunState_as_str_44d1b433_k5cb3a564__nm_init) }

fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb03e6cea__nm_init() -> Arc<String> {
return Arc::new(String::from("running"));
}

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb03e6cea() -> Arc<String> { __nm_konst(2766366020398933871u64, "k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb03e6cea", k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb03e6cea__nm_init) }

fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb279c742__nm_init() -> Arc<String> {
return Arc::new(String::from("cancelled"));
}

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb279c742() -> Arc<String> { __nm_konst(14554218732505409051u64, "k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb279c742", k_strata_storage_api_jobs_RunState_as_str_44d1b433_kb279c742__nm_init) }

fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_ke3022de3__nm_init() -> Arc<String> {
return Arc::new(String::from("completed"));
}

pub fn k_strata_storage_api_jobs_RunState_as_str_44d1b433_ke3022de3() -> Arc<String> { __nm_konst(10726820802540086018u64, "k_strata_storage_api_jobs_RunState_as_str_44d1b433_ke3022de3", k_strata_storage_api_jobs_RunState_as_str_44d1b433_ke3022de3__nm_init) }

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a(mut a0: Arc<String>) -> Tstd_Option_ae842b6e {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: u8 = 0u8;
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_15: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_16: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_17: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_18: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_19: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
let mut r_20: Tstd_Option_ae842b6e = Tstd_Option_ae842b6e::__nm_zero();
t_0 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_kd484c1ca();
t_1 = __nm_seq(&*{a0.clone()}, &*{t_0});
if (t_1) != 0 {
r_20 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c();
} else {
t_2 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_ke5bc58c9();
t_3 = __nm_seq(&*{a0.clone()}, &*{t_2});
if (t_3) != 0 {
r_19 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5();
} else {
t_4 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k62dbb9ec();
t_5 = __nm_seq(&*{a0.clone()}, &*{t_4});
if (t_5) != 0 {
r_18 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1();
} else {
t_6 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k7626d587();
t_7 = __nm_seq(&*{a0.clone()}, &*{t_6});
if (t_7) != 0 {
r_17 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d();
} else {
t_8 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k534466a6();
t_9 = __nm_seq(&*{a0.clone()}, &*{t_8});
if (t_9) != 0 {
r_16 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a();
} else {
t_10 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_kde33f2df();
t_11 = __nm_seq(&*{a0.clone()}, &*{t_10});
if (t_11) != 0 {
r_15 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423();
} else {
t_12 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k66702dd0();
t_13 = __nm_seq(&*{a0}, &*{t_12});
if (t_13) != 0 {
r_14 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6();
} else {
r_14 = k_strata_storage_api_jobs_RunState_parse_2d902f1a_k6a44392e();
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

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C5) };
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423() -> Tstd_Option_ae842b6e { __nm_konst(17934386070003085758u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k0fe80423__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C4) };
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a() -> Tstd_Option_ae842b6e { __nm_konst(8705156604040316182u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k4b99946a__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k534466a6__nm_init() -> Arc<String> {
return Arc::new(String::from("completed"));
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k534466a6() -> Arc<String> { __nm_konst(16717568360315901450u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k534466a6", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k534466a6__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k62dbb9ec__nm_init() -> Arc<String> {
return Arc::new(String::from("awaiting-approval"));
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k62dbb9ec() -> Arc<String> { __nm_konst(5593961104611125678u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k62dbb9ec", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k62dbb9ec__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k66702dd0__nm_init() -> Arc<String> {
return Arc::new(String::from("cancelled"));
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k66702dd0() -> Arc<String> { __nm_konst(4408949478795851867u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k66702dd0", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k66702dd0__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k6a44392e__nm_init() -> Tstd_Option_ae842b6e {
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C0) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k6a44392e() -> Tstd_Option_ae842b6e { __nm_konst(11880195396927957384u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k6a44392e", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k6a44392e__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C0) };
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c() -> Tstd_Option_ae842b6e { __nm_konst(7280942799657179974u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k719d951c__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k7626d587__nm_init() -> Arc<String> {
return Arc::new(String::from("compensating"));
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k7626d587() -> Arc<String> { __nm_konst(11559246480894693723u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k7626d587", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k7626d587__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C2) };
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1() -> Tstd_Option_ae842b6e { __nm_konst(18362787136056620506u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k881ee2f1__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C3) };
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d() -> Tstd_Option_ae842b6e { __nm_konst(4440989291393558268u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d", k_strata_storage_api_jobs_RunState_parse_2d902f1a_k9c5baf0d__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C6) };
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6() -> Tstd_Option_ae842b6e { __nm_konst(2218603869269490215u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6", k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb67a9db6__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5__nm_init() -> Tstd_Option_ae842b6e {
let mut t_0: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
t_0 = Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C1) };
return Tstd_Option_ae842b6e { v: Arc::new(__nm_Tstd_Option_ae842b6e::C1(t_0)) };
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5() -> Tstd_Option_ae842b6e { __nm_konst(13593328646189085850u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5", k_strata_storage_api_jobs_RunState_parse_2d902f1a_kb89effa5__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kd484c1ca__nm_init() -> Arc<String> {
return Arc::new(String::from("running"));
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kd484c1ca() -> Arc<String> { __nm_konst(6627160224193421644u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_kd484c1ca", k_strata_storage_api_jobs_RunState_parse_2d902f1a_kd484c1ca__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kde33f2df__nm_init() -> Arc<String> {
return Arc::new(String::from("failed"));
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_kde33f2df() -> Arc<String> { __nm_konst(5275795819051625883u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_kde33f2df", k_strata_storage_api_jobs_RunState_parse_2d902f1a_kde33f2df__nm_init) }

fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_ke5bc58c9__nm_init() -> Arc<String> {
return Arc::new(String::from("waiting"));
}

pub fn k_strata_storage_api_jobs_RunState_parse_2d902f1a_ke5bc58c9() -> Arc<String> { __nm_konst(3102302340337589507u64, "k_strata_storage_api_jobs_RunState_parse_2d902f1a_ke5bc58c9", k_strata_storage_api_jobs_RunState_parse_2d902f1a_ke5bc58c9__nm_init) }

pub fn k_strata_storage_api_json_AuditEntry_7008a706(mut a0: Tstrata_storage_api_AuditEntry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_storage_api_json_AuditEntry_7008a706_k90e8cdc7();
t_3 = k_strata_kernel_json_i64_7274323c(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_storage_api_json_AuditEntry_7008a706_k28b91ceb();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_storage_api_json_AuditEntry_7008a706_kc228d0c3();
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_strata_storage_api_json_AuditEntry_7008a706_ka8c4b088();
t_15 = k_strata_kernel_json_str_a5e0b490(a0.f_3);
x_16 = k_std_map_insert_a965dc39_u(t_13, x_12, t_14, t_15);
t_17 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_strata_storage_api_json_AuditEntry_7008a706_k1b92ee43();
t_19 = k_strata_kernel_json_str_a5e0b490(a0.f_4);
x_20 = k_std_map_insert_a965dc39_u(t_17, x_16, t_18, t_19);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_20)) };
}

fn k_strata_storage_api_json_AuditEntry_7008a706_k1b92ee43__nm_init() -> Arc<String> {
return Arc::new(String::from("data"));
}

pub fn k_strata_storage_api_json_AuditEntry_7008a706_k1b92ee43() -> Arc<String> { __nm_konst(3863049723550274466u64, "k_strata_storage_api_json_AuditEntry_7008a706_k1b92ee43", k_strata_storage_api_json_AuditEntry_7008a706_k1b92ee43__nm_init) }

fn k_strata_storage_api_json_AuditEntry_7008a706_k28b91ceb__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_storage_api_json_AuditEntry_7008a706_k28b91ceb() -> Arc<String> { __nm_konst(18027349700691977679u64, "k_strata_storage_api_json_AuditEntry_7008a706_k28b91ceb", k_strata_storage_api_json_AuditEntry_7008a706_k28b91ceb__nm_init) }

fn k_strata_storage_api_json_AuditEntry_7008a706_k90e8cdc7__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_storage_api_json_AuditEntry_7008a706_k90e8cdc7() -> Arc<String> { __nm_konst(15877502088423476201u64, "k_strata_storage_api_json_AuditEntry_7008a706_k90e8cdc7", k_strata_storage_api_json_AuditEntry_7008a706_k90e8cdc7__nm_init) }

fn k_strata_storage_api_json_AuditEntry_7008a706_ka8c4b088__nm_init() -> Arc<String> {
return Arc::new(String::from("correlation"));
}

pub fn k_strata_storage_api_json_AuditEntry_7008a706_ka8c4b088() -> Arc<String> { __nm_konst(7739267634170948984u64, "k_strata_storage_api_json_AuditEntry_7008a706_ka8c4b088", k_strata_storage_api_json_AuditEntry_7008a706_ka8c4b088__nm_init) }

fn k_strata_storage_api_json_AuditEntry_7008a706_kc228d0c3__nm_init() -> Arc<String> {
return Arc::new(String::from("event"));
}

pub fn k_strata_storage_api_json_AuditEntry_7008a706_kc228d0c3() -> Arc<String> { __nm_konst(4964084274765622712u64, "k_strata_storage_api_json_AuditEntry_7008a706_kc228d0c3", k_strata_storage_api_json_AuditEntry_7008a706_kc228d0c3__nm_init) }

pub fn k_strata_storage_api_ledger_audit_KIND_24e505f9(mut a0: u8) -> Arc<String> {
return k_strata_storage_api_ledger_audit_KIND_24e505f9_ka28a421d();
}

fn k_strata_storage_api_ledger_audit_KIND_24e505f9_ka28a421d__nm_init() -> Arc<String> {
return Arc::new(String::from("audit"));
}

pub fn k_strata_storage_api_ledger_audit_KIND_24e505f9_ka28a421d() -> Arc<String> { __nm_konst(1587921287196353018u64, "k_strata_storage_api_ledger_audit_KIND_24e505f9_ka28a421d", k_strata_storage_api_ledger_audit_KIND_24e505f9_ka28a421d__nm_init) }

pub fn k_strata_storage_api_ledger_audit_VERIFICA_35fba551(mut a0: u8) -> Arc<String> {
return k_strata_storage_api_ledger_audit_VERIFICA_35fba551_ka2f47441();
}

fn k_strata_storage_api_ledger_audit_VERIFICA_35fba551_ka2f47441__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger.verification"));
}

pub fn k_strata_storage_api_ledger_audit_VERIFICA_35fba551_ka2f47441() -> Arc<String> { __nm_konst(2961390690293786554u64, "k_strata_storage_api_ledger_audit_VERIFICA_35fba551_ka2f47441", k_strata_storage_api_ledger_audit_VERIFICA_35fba551_ka2f47441__nm_init) }

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f(mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>> { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>>>) };
}

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k1457dc53__nm_init() -> Arc<String> {
return Arc::new(String::from("entries"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k1457dc53() -> Arc<String> { __nm_konst(8044559575125690327u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_k1457dc53", k_strata_storage_api_ledger_audit_verifica_1169a75f_k1457dc53__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k17fd001c__nm_init() -> Arc<String> {
return Arc::new(String::from("ok"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k17fd001c() -> Arc<String> { __nm_konst(15662823654150476284u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_k17fd001c", k_strata_storage_api_ledger_audit_verifica_1169a75f_k17fd001c__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k4b1efa48__nm_init() -> Arc<String> {
return Arc::new(String::from("first_break"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k4b1efa48() -> Arc<String> { __nm_konst(13941362683952573485u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_k4b1efa48", k_strata_storage_api_ledger_audit_verifica_1169a75f_k4b1efa48__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k5afe312e__nm_init() -> Arc<String> {
return Arc::new(String::from("sequence"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k5afe312e() -> Arc<String> { __nm_konst(14607399073462305095u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_k5afe312e", k_strata_storage_api_ledger_audit_verifica_1169a75f_k5afe312e__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k9c97543a__nm_init() -> Arc<String> {
return Arc::new(String::from("account"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_k9c97543a() -> Arc<String> { __nm_konst(15418778859396235007u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_k9c97543a", k_strata_storage_api_ledger_audit_verifica_1169a75f_k9c97543a__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_ka4d65c17__nm_init() -> Arc<String> {
return Arc::new(String::from("accounts"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_ka4d65c17() -> Arc<String> { __nm_konst(17723692614075046007u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_ka4d65c17", k_strata_storage_api_ledger_audit_verifica_1169a75f_ka4d65c17__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_ka8fe5f66__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_ka8fe5f66() -> Arc<String> { __nm_konst(16505074214162120546u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_ka8fe5f66", k_strata_storage_api_ledger_audit_verifica_1169a75f_ka8fe5f66__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_kc611da80__nm_init() -> Arc<String> {
return Arc::new(String::from("code"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_kc611da80() -> Arc<String> { __nm_konst(2167811788934758886u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_kc611da80", k_strata_storage_api_ledger_audit_verifica_1169a75f_kc611da80__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_kcfd7da11__nm_init() -> Arc<String> {
return Arc::new(String::from("actor"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_kcfd7da11() -> Arc<String> { __nm_konst(1428230704036594541u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_kcfd7da11", k_strata_storage_api_ledger_audit_verifica_1169a75f_kcfd7da11__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_kdde9e7ba__nm_init() -> Arc<String> {
return Arc::new(String::from("correlation"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_kdde9e7ba() -> Arc<String> { __nm_konst(11291132497999691245u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_kdde9e7ba", k_strata_storage_api_ledger_audit_verifica_1169a75f_kdde9e7ba__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_kf9a6470c__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_kf9a6470c() -> Arc<String> { __nm_konst(5523057193440334645u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_kf9a6470c", k_strata_storage_api_ledger_audit_verifica_1169a75f_kf9a6470c__nm_init) }

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_0(mut cp_81: Tstrata_types_Context, mut a0: Arc<String>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>> {
return { let __c0 = cp_81; let __c1 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>> { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_1(mut cp_79: Tstrata_types_Context, mut cp_80: Arc<String>, mut a0: u64) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>> {
return { let __c0 = cp_79; let __c1 = cp_80; let __c2 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry> { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_2(mut cp_76: Tstrata_types_Context, mut cp_77: Arc<String>, mut cp_78: u64, mut a0: u64) -> Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry> {
return { let __c0 = cp_76; let __c1 = cp_77; let __c2 = cp_78; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_b9ebf055| -> Tstrata_storage_api_AuditEntry { k_strata_storage_api_ledger_audit_verifica_1169a75f_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry>) };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_l_3(mut cp_4: Tstrata_types_Context, mut cp_16: Arc<String>, mut cp_20: u64, mut cp_26: u64, mut a0: Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry {
let mut x_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_6: Arc<String> = Arc::new(String::new());
let mut x_7: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_21: Big = Big::default();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_27: Big = Big::default();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut v_32: Tstd_Tuple3_0ea3244b = Tstd_Tuple3_0ea3244b::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Big = Big::default();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_45: Tstd_Tuple3_0ea3244b = Tstd_Tuple3_0ea3244b::__nm_zero();
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Big = Big::default();
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_59: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_63: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_64: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_65: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_66: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_67: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_70: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_75: Arc<String> = Arc::new(String::new());
x_5 = cp_4.f_3;
x_6 = cp_4.f_4;
x_7 = cp_4.f_1;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_std_map_empty_0cbb3f3c();
t_15 = k_strata_storage_api_ledger_audit_verifica_1169a75f_kf9a6470c();
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(cp_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_13, t_14, t_15, t_17);
t_19 = k_strata_storage_api_ledger_audit_verifica_1169a75f_ka4d65c17();
t_21 = __nm_bofu(((cp_20) as u128));
t_22 = __nm_bdec(t_21);
t_23 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_22)) };
t_24 = k_std_map_insert_a965dc39_u(t_12, t_18, t_19, t_23);
t_25 = k_strata_storage_api_ledger_audit_verifica_1169a75f_k1457dc53();
t_27 = __nm_bofu(((cp_26) as u128));
t_28 = __nm_bdec(t_27);
t_29 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_28)) };
t_30 = k_std_map_insert_a965dc39_u(t_11, t_24, t_25, t_29);
t_31 = k_strata_storage_api_ledger_audit_verifica_1169a75f_k17fd001c();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b9ebf055::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
v_32 = __f0.clone();
r_33 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_34 = ((r_33) ^ (1u8));
t_35 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_34)) };
t_36 = k_std_map_insert_a965dc39_u(t_10, t_30, t_31, t_35);
t_37 = k_strata_storage_api_ledger_audit_verifica_1169a75f_kdde9e7ba();
t_38 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(x_6.clone())) };
t_39 = k_std_map_insert_a965dc39_u(t_9, t_36, t_37, t_38);
t_40 = k_strata_storage_api_ledger_audit_verifica_1169a75f_ka8fe5f66();
t_41 = __nm_bofs(((x_5.f_0.clone()) as i128));
t_42 = __nm_bdec(t_41);
t_43 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_42)) };
x_44 = k_std_map_insert_a965dc39_u(t_8, t_39, t_40, t_43);
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b9ebf055::C0 => {
r_64 = x_44;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = k_strata_storage_api_ledger_audit_verifica_1169a75f_k4b1efa48();
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_std_map_empty_0cbb3f3c();
t_52 = k_strata_storage_api_ledger_audit_verifica_1169a75f_k9c97543a();
t_53 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_45.f_0)) };
t_54 = k_std_map_insert_a965dc39_u(t_50, t_51, t_52, t_53);
t_55 = k_strata_storage_api_ledger_audit_verifica_1169a75f_k5afe312e();
t_56 = __nm_bofu(((v_45.f_1) as u128));
t_57 = __nm_bdec(t_56);
t_58 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_57)) };
t_59 = k_std_map_insert_a965dc39_u(t_49, t_54, t_55, t_58);
t_60 = k_strata_storage_api_ledger_audit_verifica_1169a75f_kc611da80();
t_61 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_45.f_2)) };
t_62 = k_std_map_insert_a965dc39_u(t_48, t_59, t_60, t_61);
t_63 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_62)) };
r_64 = k_std_map_insert_a965dc39_u(t_46, x_44, t_47, t_63);
}
_ => {
__nm_trap();
}
}
}
x_65 = r_64;
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_70 = x_65;
}
__nm_Tstrata_types_Principal::C1 => {
r_70 = x_65;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_66 = __f0;
t_67 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_68 = k_strata_storage_api_ledger_audit_verifica_1169a75f_kcfd7da11();
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_66.f_0)) };
r_70 = k_std_map_insert_a965dc39_u(t_67, x_65, t_68, t_69);
}
_ => {
__nm_trap();
}
}
}
x_71 = r_70;
t_72 = k_strata_storage_api_ledger_audit_KIND_24e505f9(0u8);
t_73 = k_strata_storage_api_ledger_audit_VERIFICA_35fba551(0u8);
t_74 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_71)) };
t_75 = k_strata_kernel_json_text_9f83c7e0(t_74);
return Tstrata_storage_api_AuditEntry { f_0: x_5.f_0, f_1: t_72, f_2: t_73, f_3: x_6, f_4: t_75 };
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u(mut a0: Tstrata_types_Context, mut a1: Arc<String>, mut a2: u64, mut a3: u64, mut a4: Tstd_Option_b9ebf055) -> Tstrata_storage_api_AuditEntry {
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_1: Arc<String> = Arc::new(String::new());
let mut x_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Big = Big::default();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Big = Big::default();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut v_24: Tstd_Tuple3_0ea3244b = Tstd_Tuple3_0ea3244b::__nm_zero();
let mut r_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Big = Big::default();
let mut t_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_37: Tstd_Tuple3_0ea3244b = Tstd_Tuple3_0ea3244b::__nm_zero();
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_43: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Big = Big::default();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_55: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_63: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_67: Arc<String> = Arc::new(String::new());
x_0 = a0.f_3;
x_1 = a0.f_4;
x_2 = a0.f_1;
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_empty_0cbb3f3c();
t_10 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k66f26aeb();
t_11 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1)) };
t_12 = k_std_map_insert_a965dc39_u(t_8, t_9, t_10, t_11);
t_13 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kcee01db5();
t_14 = __nm_bofu(((a2) as u128));
t_15 = __nm_bdec(t_14);
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_15)) };
t_17 = k_std_map_insert_a965dc39_u(t_7, t_12, t_13, t_16);
t_18 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_ke4761217();
t_19 = __nm_bofu(((a3) as u128));
t_20 = __nm_bdec(t_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_6, t_17, t_18, t_21);
t_23 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kfd4ca26d();
{ let __nm_s = a4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b9ebf055::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
v_24 = __f0.clone();
r_25 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_26 = ((r_25) ^ (1u8));
t_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_26)) };
t_28 = k_std_map_insert_a965dc39_u(t_5, t_22, t_23, t_27);
t_29 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k3b8736a5();
t_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(x_1.clone())) };
t_31 = k_std_map_insert_a965dc39_u(t_4, t_28, t_29, t_30);
t_32 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5196c3e5();
t_33 = __nm_bofs(((x_0.f_0.clone()) as i128));
t_34 = __nm_bdec(t_33);
t_35 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_34)) };
x_36 = k_std_map_insert_a965dc39_u(t_3, t_31, t_32, t_35);
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b9ebf055::C0 => {
r_56 = x_36;
}
__nm_Tstd_Option_b9ebf055::C1(__f0) => {
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5e08471d();
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = k_std_map_empty_0cbb3f3c();
t_44 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k373d72ec();
t_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_37.f_0)) };
t_46 = k_std_map_insert_a965dc39_u(t_42, t_43, t_44, t_45);
t_47 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k9f7531a0();
t_48 = __nm_bofu(((v_37.f_1) as u128));
t_49 = __nm_bdec(t_48);
t_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_49)) };
t_51 = k_std_map_insert_a965dc39_u(t_41, t_46, t_47, t_50);
t_52 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kd2bdc51b();
t_53 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_37.f_2)) };
t_54 = k_std_map_insert_a965dc39_u(t_40, t_51, t_52, t_53);
t_55 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_54)) };
r_56 = k_std_map_insert_a965dc39_u(t_38, x_36, t_39, t_55);
}
_ => {
__nm_trap();
}
}
}
x_57 = r_56;
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C0 => {
r_62 = x_57;
}
__nm_Tstrata_types_Principal::C1 => {
r_62 = x_57;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_58 = __f0;
t_59 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_60 = k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kb5f86400();
t_61 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_58.f_0)) };
r_62 = k_std_map_insert_a965dc39_u(t_59, x_57, t_60, t_61);
}
_ => {
__nm_trap();
}
}
}
x_63 = r_62;
t_64 = k_strata_storage_api_ledger_audit_KIND_24e505f9(0u8);
t_65 = k_strata_storage_api_ledger_audit_VERIFICA_35fba551(0u8);
t_66 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_63)) };
t_67 = k_strata_kernel_json_text_9f83c7e0(t_66);
return Tstrata_storage_api_AuditEntry { f_0: x_0.f_0, f_1: t_64, f_2: t_65, f_3: x_1, f_4: t_67 };
}

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k373d72ec__nm_init() -> Arc<String> {
return Arc::new(String::from("account"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k373d72ec() -> Arc<String> { __nm_konst(12022165019152653105u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k373d72ec", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k373d72ec__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k3b8736a5__nm_init() -> Arc<String> {
return Arc::new(String::from("correlation"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k3b8736a5() -> Arc<String> { __nm_konst(18127183701808666346u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k3b8736a5", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k3b8736a5__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5196c3e5__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5196c3e5() -> Arc<String> { __nm_konst(9006226367135511993u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5196c3e5", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5196c3e5__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5e08471d__nm_init() -> Arc<String> {
return Arc::new(String::from("first_break"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5e08471d() -> Arc<String> { __nm_konst(12855926350572357806u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5e08471d", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k5e08471d__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k66f26aeb__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k66f26aeb() -> Arc<String> { __nm_konst(17045813422412192930u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k66f26aeb", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k66f26aeb__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k9f7531a0__nm_init() -> Arc<String> {
return Arc::new(String::from("sequence"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k9f7531a0() -> Arc<String> { __nm_konst(3002456405457942494u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k9f7531a0", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_k9f7531a0__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kb5f86400__nm_init() -> Arc<String> {
return Arc::new(String::from("actor"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kb5f86400() -> Arc<String> { __nm_konst(15850692002614485326u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kb5f86400", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kb5f86400__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kcee01db5__nm_init() -> Arc<String> {
return Arc::new(String::from("accounts"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kcee01db5() -> Arc<String> { __nm_konst(288197996630628334u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kcee01db5", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kcee01db5__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kd2bdc51b__nm_init() -> Arc<String> {
return Arc::new(String::from("code"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kd2bdc51b() -> Arc<String> { __nm_konst(7635776840889215461u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kd2bdc51b", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kd2bdc51b__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_ke4761217__nm_init() -> Arc<String> {
return Arc::new(String::from("entries"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_ke4761217() -> Arc<String> { __nm_konst(10568231886844085479u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_ke4761217", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_ke4761217__nm_init) }

fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kfd4ca26d__nm_init() -> Arc<String> {
return Arc::new(String::from("ok"));
}

pub fn k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kfd4ca26d() -> Arc<String> { __nm_konst(6466900502602300954u64, "k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kfd4ca26d", k_strata_storage_api_ledger_audit_verifica_1169a75f_u_kfd4ca26d__nm_init) }

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1(mut a0: Tstrata_storage_api_resident_HeldHeader) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>> { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>>>) };
}

fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k6a1b4cd2__nm_init() -> Tstd_Option_7f437f1b {
return Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k6a1b4cd2() -> Tstd_Option_7f437f1b { __nm_konst(14117788150713473325u64, "k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k6a1b4cd2", k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k6a1b4cd2__nm_init) }

fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k97d54c07__nm_init() -> Tstd_Option_ac97cff9 {
return Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k97d54c07() -> Tstd_Option_ac97cff9 { __nm_konst(3743298795502659137u64, "k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k97d54c07", k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k97d54c07__nm_init) }

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_0(mut cp_16: Tstrata_storage_api_resident_HeldHeader, mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>> {
return { let __c0 = cp_16; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_StateRevision| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>> { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_1(mut cp_14: Tstrata_storage_api_resident_HeldHeader, mut cp_15: Tstrata_types_TenantId, mut a0: Tstrata_types_StateRevision) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState> { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState>>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_2(mut cp_11: Tstrata_storage_api_resident_HeldHeader, mut cp_12: Tstrata_types_TenantId, mut cp_13: Tstrata_types_StateRevision, mut a0: u64) -> Arc<dyn Fn(u64) -> Tstrata_types_TenantState> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = cp_13; let __c3 = a0; (Arc::new(move |_a0: u64| -> Tstrata_types_TenantState { k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_TenantState>) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_l_3(mut cp_4: Tstrata_storage_api_resident_HeldHeader, mut cp_5: Tstrata_types_TenantId, mut cp_6: Tstrata_types_StateRevision, mut cp_7: u64, mut a0: u64) -> Tstrata_types_TenantState {
let mut t_8: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_9: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_10: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
t_8 = k_std_map_empty_9d4dbf2a();
t_9 = k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k6a1b4cd2();
t_10 = k_strata_storage_api_resident_HeldHeader_s_000e9cd1_k97d54c07();
return Tstrata_types_TenantState { f_0: cp_5, f_1: cp_4.f_1, f_2: cp_6, f_3: cp_7, f_4: a0, f_5: cp_4.f_2, f_6: cp_4.f_3, f_7: t_8, f_8: cp_4.f_4, f_9: t_9, f_10: t_10 };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u(mut a0: Tstrata_storage_api_resident_HeldHeader, mut a1: Tstrata_types_TenantId, mut a2: Tstrata_types_StateRevision, mut a3: u64, mut a4: u64) -> Tstrata_types_TenantState {
let mut t_0: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_1: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_2: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
t_0 = k_std_map_empty_9d4dbf2a();
t_1 = k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k78b6a58a();
t_2 = k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k145c519e();
return Tstrata_types_TenantState { f_0: a1, f_1: a0.f_1, f_2: a2, f_3: a3, f_4: a4, f_5: a0.f_2, f_6: a0.f_3, f_7: t_0, f_8: a0.f_4, f_9: t_1, f_10: t_2 };
}

fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k145c519e__nm_init() -> Tstd_Option_ac97cff9 {
return Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k145c519e() -> Tstd_Option_ac97cff9 { __nm_konst(3883555325158714977u64, "k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k145c519e", k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k145c519e__nm_init) }

fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k78b6a58a__nm_init() -> Tstd_Option_7f437f1b {
return Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
}

pub fn k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k78b6a58a() -> Tstd_Option_7f437f1b { __nm_konst(14098771130524472887u64, "k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k78b6a58a", k_strata_storage_api_resident_HeldHeader_s_000e9cd1_u_k78b6a58a__nm_init) }

pub fn k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(mut a0: u8) -> Arc<String> {
return k_strata_storage_api_sealed_BLIND_PREFIX_bc001665_k83a8f8c6();
}

fn k_strata_storage_api_sealed_BLIND_PREFIX_bc001665_k83a8f8c6__nm_init() -> Arc<String> {
return Arc::new(String::from("blind:v1:"));
}

pub fn k_strata_storage_api_sealed_BLIND_PREFIX_bc001665_k83a8f8c6() -> Arc<String> { __nm_konst(7835161846025373213u64, "k_strata_storage_api_sealed_BLIND_PREFIX_bc001665_k83a8f8c6", k_strata_storage_api_sealed_BLIND_PREFIX_bc001665_k83a8f8c6__nm_init) }

pub fn k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(mut a0: u8) -> Arc<String> {
return k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c_kc55b3f41();
}

fn k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c_kc55b3f41__nm_init() -> Arc<String> {
return Arc::new(String::from("sealed:v1:"));
}

pub fn k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c_kc55b3f41() -> Arc<String> { __nm_konst(15807574863159372467u64, "k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c_kc55b3f41", k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c_kc55b3f41__nm_init) }

pub fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce(mut a0: Tstrata_storage_api_sealed_Token) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_1: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_2: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_3: u32 = 0u32;
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut r_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut r_18: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut r_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_str_chars_34ebed42(a0.f_1);
t_1 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.storage_api.sealed.Token.blind_hashes");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = (((t_3) == (44u32)) as u8);
if (t_7) != 0 {
t_8 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kea41e132();
t_9 = __nm_seq(&*{t_2.f_1.clone()}, &*{t_8});
t_10 = ((t_9) ^ (1u8));
if (t_10) != 0 {
r_11 = { let mut __t = t_2.f_0; let __v = t_2.f_1; __nm_push("strata.storage_api.sealed.Token.blind_hashes", &mut __t, __v); __t };
} else {
r_11 = t_2.f_0;
}
t_12 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kea41e132();
r_18 = Tstd_Tuple2_c0727e14 { f_0: r_11, f_1: t_12 };
} else {
t_13 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb();
t_14 = k_std_char_code_b1b749bb(t_3);
t_15 = { let mut __t = t_13; let __v = t_14; __nm_push("strata.storage_api.sealed.Token.blind_hashes", &mut __t, __v); __t };
t_16 = k_std_unicode_encode_7dd1ca56(t_15);
t_17 = __nm_cat(t_2.f_1, &*{t_16});
r_18 = Tstd_Tuple2_c0727e14 { f_0: t_2.f_0, f_1: t_17 };
}
t_2 = r_18;
t_4 = (t_4).wrapping_add(1u64);
}
t_19 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kea41e132();
t_20 = __nm_seq(&*{t_2.f_1.clone()}, &*{t_19});
t_21 = ((t_20) ^ (1u8));
if (t_21) != 0 {
r_22 = { let mut __t = t_2.f_0; let __v = t_2.f_1; __nm_push("strata.storage_api.sealed.Token.blind_hashes", &mut __t, __v); __t };
} else {
r_22 = t_2.f_0;
}
return r_22;
}

fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194__nm_init() -> Tstd_Tuple2_c0727e14 {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_c0727e14 { f_0: t_0, f_1: Arc::new(String::new()) };
}

pub fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194() -> Tstd_Tuple2_c0727e14 { __nm_konst(2821920456787832798u64, "k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194", k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_k71b61194__nm_init) }

fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb() -> Arc<Vec<Big>> { __nm_konst(16539251899950186174u64, "k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb", k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kc41147cb__nm_init) }

fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kea41e132__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kea41e132() -> Arc<String> { __nm_konst(10216296021835140704u64, "k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kea41e132", k_strata_storage_api_sealed_Token_blind_ha_dbee29ce_kea41e132__nm_init) }

pub fn k_strata_storage_api_sealed_blind_value_de578cf7(mut a0: Arc<String>) -> Tstrata_types_Value {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<String> = Arc::new(String::new());
t_0 = k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(0u8);
t_1 = __nm_cat(t_0, &*{a0});
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1)) };
}

pub fn k_strata_storage_api_sealed_index_values_a15a129f(mut a0: Tstrata_types_Value) -> Tstd_Option_1153bb03 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut v_4: Tstrata_storage_api_sealed_Token = Tstrata_storage_api_sealed_Token::__nm_zero();
let mut x_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_7: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Value { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>);
let mut t_8: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut r_12: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
let mut v_13: i64 = 0i64;
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_15: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_16: Tstd_Option_1153bb03 = Tstd_Option_1153bb03::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_16 = k_strata_storage_api_sealed_index_values_a15a129f_k4362c330();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0;
r_16 = k_strata_storage_api_sealed_index_values_a15a129f_k4362c330();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0;
r_16 = k_strata_storage_api_sealed_index_values_a15a129f_k4362c330();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0;
t_3 = k_strata_storage_api_sealed_parse_token_ca831549(v_2);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5a6bc32e::C0 => {
r_12 = k_strata_storage_api_sealed_index_values_a15a129f_k4362c330();
}
__nm_Tstd_Option_5a6bc32e::C1(__f0) => {
v_4 = __f0;
x_5 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce(v_4);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Value { k_strata_storage_api_sealed_index_values_a15a129f_l_6(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Value>) };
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
v_13 = __f0;
r_16 = k_strata_storage_api_sealed_index_values_a15a129f_k4362c330();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_14 = __f0;
r_16 = k_strata_storage_api_sealed_index_values_a15a129f_k4362c330();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_15 = __f0;
r_16 = k_strata_storage_api_sealed_index_values_a15a129f_k4362c330();
}
_ => {
__nm_trap();
}
}
}
return r_16;
}

fn k_strata_storage_api_sealed_index_values_a15a129f_k4362c330__nm_init() -> Tstd_Option_1153bb03 {
return Tstd_Option_1153bb03 { v: Arc::new(__nm_Tstd_Option_1153bb03::C0) };
}

pub fn k_strata_storage_api_sealed_index_values_a15a129f_k4362c330() -> Tstd_Option_1153bb03 { __nm_konst(12759256080281067682u64, "k_strata_storage_api_sealed_index_values_a15a129f_k4362c330", k_strata_storage_api_sealed_index_values_a15a129f_k4362c330__nm_init) }

pub fn k_strata_storage_api_sealed_index_values_a15a129f_l_6(mut a0: Arc<String>) -> Tstrata_types_Value {
return k_strata_storage_api_sealed_blind_value_de578cf7(a0);
}

pub fn k_strata_storage_api_sealed_parse_token_ca831549(mut a0: Arc<String>) -> Tstd_Option_5a6bc32e {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut x_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut x_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u64 = 0u64;
let mut x_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut x_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u64 = 0u64;
let mut x_31: Arc<String> = Arc::new(String::new());
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u64 = 0u64;
let mut x_35: Arc<String> = Arc::new(String::new());
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u64 = 0u64;
let mut x_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: u8 = 0u8;
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: Tstrata_storage_api_sealed_Token = Tstrata_storage_api_sealed_Token::__nm_zero();
let mut r_51: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut r_52: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut r_53: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut r_54: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
t_0 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_1 = k_std_str_starts_with_27c40306_u(a0.clone(), t_0);
if (t_1) != 0 {
t_2 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_3 = __nm_bofu(((__nm_sblen(&*{t_2})) as u128));
t_4 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_5 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_6 = __nm_bofu(((__nm_sblen(&*{t_5})) as u128));
t_7 = __nm_bsub(t_4, t_6);
t_8 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(t_7.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_8.clone(), t_3.clone()), t_7.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_9 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(t_7.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_9)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_10 = __nm_sslice(&*{a0}, ((__nm_btos(t_3)) as u64), ((__nm_btos(t_7)) as u64));
t_11 = k_strata_storage_api_sealed_parse_token_ca831549_kd7ff9d43();
x_12 = k_std_str_find_f01bda8b_u(x_10.clone(), t_11);
t_13 = Big::S(0i64);
t_14 = __nm_blt(x_12.clone(), t_13);
if (t_14) != 0 {
r_53 = k_strata_storage_api_sealed_parse_token_ca831549_kc0642251();
} else {
t_15 = Big::S(1i64);
t_16 = __nm_badd(x_12.clone(), t_15);
t_17 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
t_18 = Big::S(1i64);
t_19 = __nm_badd(x_12.clone(), t_18);
t_20 = __nm_bsub(t_17, t_19);
t_21 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), t_16.clone())) | (__nm_blt(__nm_bsub(t_21.clone(), t_16.clone()), t_20.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_22 = (((__nm_btos(t_16.clone())) as u64)).wrapping_add(((__nm_btos(t_20.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_16.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_22)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_23 = __nm_sslice(&*{x_10.clone()}, ((__nm_btos(t_16)) as u64), ((__nm_btos(t_20)) as u64));
t_24 = k_strata_storage_api_sealed_parse_token_ca831549_kd7ff9d43();
x_25 = k_std_str_find_f01bda8b_u(x_23.clone(), t_24);
t_26 = Big::S(0i64);
t_27 = __nm_blt(x_25.clone(), t_26);
if (t_27) != 0 {
r_52 = k_strata_storage_api_sealed_parse_token_ca831549_kc0642251();
} else {
t_28 = Big::S(0i64);
t_29 = __nm_bofu(((__nm_sblen(&*{x_10.clone()})) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (((__nm_blt(x_12.clone(), Big::S(0i64))) | (((__nm_blt(t_29.clone(), t_28.clone())) | (__nm_blt(__nm_bsub(t_29.clone(), t_28.clone()), x_12.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_30 = (((__nm_btos(t_28.clone())) as u64)).wrapping_add(((__nm_btos(x_12.clone())) as u64));
if ((((((__nm_sbound(&*{x_10.clone()}, ((__nm_btos(t_28.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_10.clone()}, t_30)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_31 = __nm_sslice(&*{x_10}, ((__nm_btos(t_28)) as u64), ((__nm_btos(x_12)) as u64));
t_32 = Big::S(0i64);
t_33 = __nm_bofu(((__nm_sblen(&*{x_23.clone()})) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(x_25.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), t_32.clone())) | (__nm_blt(__nm_bsub(t_33.clone(), t_32.clone()), x_25.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_34 = (((__nm_btos(t_32.clone())) as u64)).wrapping_add(((__nm_btos(x_25.clone())) as u64));
if ((((((__nm_sbound(&*{x_23.clone()}, ((__nm_btos(t_32.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_23.clone()}, t_34)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_35 = __nm_sslice(&*{x_23.clone()}, ((__nm_btos(t_32)) as u64), ((__nm_btos(x_25.clone())) as u64));
t_36 = Big::S(1i64);
t_37 = __nm_badd(x_25.clone(), t_36);
t_38 = __nm_bofu(((__nm_sblen(&*{x_23.clone()})) as u128));
t_39 = Big::S(1i64);
t_40 = __nm_badd(x_25, t_39);
t_41 = __nm_bsub(t_38, t_40);
t_42 = __nm_bofu(((__nm_sblen(&*{x_23.clone()})) as u128));
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (((__nm_blt(t_41.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), t_37.clone())) | (__nm_blt(__nm_bsub(t_42.clone(), t_37.clone()), t_41.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_43 = (((__nm_btos(t_37.clone())) as u64)).wrapping_add(((__nm_btos(t_41.clone())) as u64));
if ((((((__nm_sbound(&*{x_23.clone()}, ((__nm_btos(t_37.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_23.clone()}, t_43)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.parse_token", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_44 = __nm_sslice(&*{x_23}, ((__nm_btos(t_37)) as u64), ((__nm_btos(t_41)) as u64));
t_45 = k_strata_storage_api_sealed_parse_token_ca831549_k05909632();
t_46 = __nm_seq(&*{x_31.clone()}, &*{t_45});
t_47 = k_strata_storage_api_sealed_parse_token_ca831549_k05909632();
t_48 = __nm_seq(&*{x_44.clone()}, &*{t_47});
t_49 = ((t_46) | (t_48));
if (t_49) != 0 {
r_51 = k_strata_storage_api_sealed_parse_token_ca831549_kc0642251();
} else {
t_50 = Tstrata_storage_api_sealed_Token { f_0: x_31, f_1: x_35, f_2: x_44 };
r_51 = Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C1(t_50)) };
}
r_52 = r_51;
}
r_53 = r_52;
}
r_54 = r_53;
} else {
r_54 = k_strata_storage_api_sealed_parse_token_ca831549_kc0642251();
}
return r_54;
}

fn k_strata_storage_api_sealed_parse_token_ca831549_k05909632__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_storage_api_sealed_parse_token_ca831549_k05909632() -> Arc<String> { __nm_konst(332941783065611905u64, "k_strata_storage_api_sealed_parse_token_ca831549_k05909632", k_strata_storage_api_sealed_parse_token_ca831549_k05909632__nm_init) }

fn k_strata_storage_api_sealed_parse_token_ca831549_kc0642251__nm_init() -> Tstd_Option_5a6bc32e {
return Tstd_Option_5a6bc32e { v: Arc::new(__nm_Tstd_Option_5a6bc32e::C0) };
}

pub fn k_strata_storage_api_sealed_parse_token_ca831549_kc0642251() -> Tstd_Option_5a6bc32e { __nm_konst(2180226975019384822u64, "k_strata_storage_api_sealed_parse_token_ca831549_kc0642251", k_strata_storage_api_sealed_parse_token_ca831549_kc0642251__nm_init) }

fn k_strata_storage_api_sealed_parse_token_ca831549_kd7ff9d43__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_storage_api_sealed_parse_token_ca831549_kd7ff9d43() -> Arc<String> { __nm_konst(6332919314297131567u64, "k_strata_storage_api_sealed_parse_token_ca831549_kd7ff9d43", k_strata_storage_api_sealed_parse_token_ca831549_kd7ff9d43__nm_init) }

pub fn k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_storage_api_segment_jobs_day_star_0fcc8f6a(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: Big = Big::default();
let mut t_1: i64 = 0i64;
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut t_6: i64 = 0i64;
t_0 = __nm_bofs(((a0.f_0) as i128));
t_1 = k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(0u8);
t_2 = __nm_bofs(((t_1) as i128));
t_3 = k_std_int_div_euclid_e279a2e8_u(t_0, t_2);
if (((__nm_blt(t_3.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_3.clone())))) != 0 {
__nm_fail("strata.storage_api.segment_jobs.day_start", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_4 = ((__nm_btos(t_3)) as i64);
t_5 = k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(0u8);
t_6 = (t_4).wrapping_mul(t_5);
return Tstrata_types_Timestamp { f_0: t_6 };
}

pub fn k_strata_storage_api_segment_jobs_next_day_d71adf15(mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Timestamp {
let mut t_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_1: i64 = 0i64;
let mut t_2: i64 = 0i64;
t_0 = k_strata_storage_api_segment_jobs_day_star_0fcc8f6a(a0);
t_1 = k_strata_storage_api_segment_jobs_DAY_MS_b593aefe(0u8);
t_2 = (t_0.f_0).wrapping_add(t_1);
return Tstrata_types_Timestamp { f_0: t_2 };
}

pub fn k_strata_storage_api_writer_FENCED_6bdeae30(mut a0: u8) -> Arc<String> {
return k_strata_storage_api_writer_FENCED_6bdeae30_kf4efae86();
}

fn k_strata_storage_api_writer_FENCED_6bdeae30_kf4efae86__nm_init() -> Arc<String> {
return Arc::new(String::from("the tenant is now written by another writer; nothing was committed, send the request again"));
}

pub fn k_strata_storage_api_writer_FENCED_6bdeae30_kf4efae86() -> Arc<String> { __nm_konst(6966277301932358097u64, "k_strata_storage_api_writer_FENCED_6bdeae30_kf4efae86", k_strata_storage_api_writer_FENCED_6bdeae30_kf4efae86__nm_init) }

pub fn k_strata_storage_api_writer_is_fenced_2cd687c1(mut a0: Tstrata_storage_api_ExecuteError) -> u8 {
let mut v_0: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_1: Tstrata_storage_api_StoreError = Tstrata_storage_api_StoreError::__nm_zero();
let mut v_2: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut v_3: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut v_4: Tstd_Option_e0e5a386 = Tstd_Option_e0e5a386::__nm_zero();
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut v_9: Arc<String> = Arc::new(String::new());
let mut r_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_ExecuteError::C0(__f0) => {
v_0 = __f0;
r_11 = 0u8;
}
__nm_Tstrata_storage_api_ExecuteError::C1(__f0) => {
v_1 = __f0;
{ let __nm_s = v_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_storage_api_StoreError::C0(__f0, __f1, __f2) => {
v_2 = __f0;
v_3 = __f1;
v_4 = __f2;
r_10 = 0u8;
}
__nm_Tstrata_storage_api_StoreError::C1(__f0) => {
v_5 = __f0;
r_10 = 0u8;
}
__nm_Tstrata_storage_api_StoreError::C2(__f0) => {
v_6 = __f0;
r_10 = 0u8;
}
__nm_Tstrata_storage_api_StoreError::C3(__f0) => {
v_7 = __f0;
t_8 = k_strata_storage_api_writer_FENCED_6bdeae30(0u8);
r_10 = __nm_seq(&*{v_7}, &*{t_8});
}
__nm_Tstrata_storage_api_StoreError::C4(__f0) => {
v_9 = __f0;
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

