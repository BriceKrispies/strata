#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_char_cyc_1::*;
use nma_std_char_cyc_2::*;
use nma_std_char_cyc_3::*;
use nma_std_char_cyc_4::*;
use nma_std_cmp::*;
use nma_std_crypto::*;
use nma_std_eq::*;
use nma_std_f64::*;
use nma_std_int::*;
use nma_std_json::*;
use nma_std_set::*;
use nma_std_utf8::*;
use nma_strata_kernel::*;
use nma_strata_kernel_automation::*;
use nma_strata_kernel_bulk::*;
use nma_strata_kernel_canon::*;
use nma_strata_kernel_debug::*;
use nma_strata_kernel_expr_cyc::*;
use nma_strata_kernel_intent::*;
use nma_strata_kernel_json::*;
use nma_strata_kernel_json_str::*;
use nma_strata_kernel_json_types_1::*;
use nma_strata_kernel_json_types_2::*;
use nma_strata_kernel_ledger::*;
use nma_strata_kernel_ledger_expiry::*;
use nma_strata_kernel_limits::*;
use nma_strata_kernel_model::*;
use nma_strata_kernel_model_core::*;
use nma_strata_kernel_query_plan_cyc::*;
use nma_strata_kernel_schema::*;
use nma_strata_kernel_scoped::*;
use nma_strata_kernel_segments::*;
use nma_strata_kernel_state::*;
use nma_strata_kernel_subject_export::*;
use nma_strata_kernel_summary::*;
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
pub enum __nm_Tstd_Option_1b8817ab {
C0,
C1(Tstrata_storage_api_IdempotencyEntry),
}
#[derive(Clone)]
pub struct Tstd_Option_1b8817ab { pub v: Arc<__nm_Tstd_Option_1b8817ab> }

impl Tstd_Option_1b8817ab {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_1b8817ab { v: Arc::new(__nm_Tstd_Option_1b8817ab::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_2583610b {
C0,
C1(Tstrata_storage_api_jobs_NewJob),
}
#[derive(Clone)]
pub struct Tstd_Option_2583610b { pub v: Arc<__nm_Tstd_Option_2583610b> }

impl Tstd_Option_2583610b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) } }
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
pub enum __nm_Tstd_Option_5fc6fa5f {
C0,
C1(Tstrata_storage_api_schedules_Schedule),
}
#[derive(Clone)]
pub struct Tstd_Option_5fc6fa5f { pub v: Arc<__nm_Tstd_Option_5fc6fa5f> }

impl Tstd_Option_5fc6fa5f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_5fc6fa5f { v: Arc::new(__nm_Tstd_Option_5fc6fa5f::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_7baa9830 {
C0,
C1(Tstrata_storage_api_jobs_ApprovalDecision),
}
#[derive(Clone)]
pub struct Tstd_Option_7baa9830 { pub v: Arc<__nm_Tstd_Option_7baa9830> }

impl Tstd_Option_7baa9830 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_7baa9830 { v: Arc::new(__nm_Tstd_Option_7baa9830::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_80385f61 {
C0,
C1(Tstrata_storage_api_jobs_ApprovalRecord),
}
#[derive(Clone)]
pub struct Tstd_Option_80385f61 { pub v: Arc<__nm_Tstd_Option_80385f61> }

impl Tstd_Option_80385f61 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_80385f61 { v: Arc::new(__nm_Tstd_Option_80385f61::C0) } }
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
pub enum __nm_Tstd_Option_ff6573ca {
C0,
C1(Tstrata_storage_api_ThrottleRow),
}
#[derive(Clone)]
pub struct Tstd_Option_ff6573ca { pub v: Arc<__nm_Tstd_Option_ff6573ca> }

impl Tstd_Option_ff6573ca {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_ff6573ca { v: Arc::new(__nm_Tstd_Option_ff6573ca::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_0a296f27 {
pub f_0: Tstrata_storage_api_schedules_Schedule,
pub f_1: Tstd_Option_2583610b,
}

impl Tstd_Tuple2_0a296f27 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0a296f27 { f_0: Tstrata_storage_api_schedules_Schedule { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Tstrata_types_Timestamp { f_0: 0i64 }, f_3: 0u8, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: 0u64, f_6: 0u64, f_7: 0u64, f_8: Tstrata_types_Timestamp { f_0: 0i64 } }, f_1: Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) } } }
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
pub struct Tstd_Tuple2_84c4f15d {
pub f_0: Arc<Vec<Tstrata_storage_api_jobs_NewJob>>,
pub f_1: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>>,
}

impl Tstd_Tuple2_84c4f15d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_84c4f15d { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_d45d7b71 {
pub f_0: Tstrata_storage_api_generation_Generation,
pub f_1: Arc<Vec<Tstrata_storage_api_Commit>>,
}

impl Tstd_Tuple2_d45d7b71 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_d45d7b71 { f_0: Tstrata_storage_api_generation_Generation { f_0: 0u128, f_1: 0u64 }, f_1: Arc::new(Vec::new()) } }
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
pub struct Tstrata_storage_api_Commit {
pub f_0: Tstrata_types_StateDelta,
pub f_1: Arc<Vec<Tstrata_types_DomainEvent>>,
pub f_2: Tstrata_storage_api_JournalEntry,
pub f_3: Arc<Vec<Tstrata_types_PrincipalId>>,
pub f_4: Tstd_Option_1b8817ab,
pub f_5: Arc<Vec<Tstrata_storage_api_jobs_NewJob>>,
pub f_6: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>>,
pub f_7: Arc<Vec<Tstrata_storage_api_AuditEntry>>,
pub f_8: Tstd_Option_e0e5a386,
}

impl Tstrata_storage_api_Commit {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_Commit { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Tstrata_storage_api_JournalEntry { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: Arc::<str>::from(""), f_4: Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C0(Arc::<str>::from(""), Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") })) }, f_5: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_6: Arc::<str>::from(""), f_7: Arc::<str>::from("") }, f_3: Arc::new(Vec::new()), f_4: Tstd_Option_1b8817ab { v: Arc::new(__nm_Tstd_Option_1b8817ab::C0) }, f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Tstd_Option_e0e5a386 { v: Arc::new(__nm_Tstd_Option_e0e5a386::C0) } } }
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
pub struct Tstrata_storage_api_IdempotencyEntry {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Arc<str>,
pub f_3: Tstrata_types_Timestamp,
pub f_4: i64,
pub f_5: Tstrata_types_TransitionResult,
}

impl Tstrata_storage_api_IdempotencyEntry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_IdempotencyEntry { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Arc::<str>::from(""), f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: 0i64, f_5: Tstrata_types_TransitionResult { f_0: Tstrata_types_StateDelta { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C0) } } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_JournalEntry {
pub f_0: Tstrata_types_TenantId,
pub f_1: Tstd_Option_41bef1c5,
pub f_2: Tstrata_types_StateRevision,
pub f_3: Arc<str>,
pub f_4: Tstrata_types_Intent,
pub f_5: Tstrata_types_Context,
pub f_6: Arc<str>,
pub f_7: Arc<str>,
}

impl Tstrata_storage_api_JournalEntry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_JournalEntry { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) }, f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: Arc::<str>::from(""), f_4: Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C0(Arc::<str>::from(""), Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") })) }, f_5: Tstrata_types_Context { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: Tstd_Option_a1cfebd0 { v: Arc::new(__nm_Tstd_Option_a1cfebd0::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Arc::<str>::from(""), f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_5db7c0d0 { v: Arc::new(__nm_Tstd_Option_5db7c0d0::C0) }, f_8: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_9: Tstd_Option_b1f4c429 { v: Arc::new(__nm_Tstd_Option_b1f4c429::C0) } }, f_6: Arc::<str>::from(""), f_7: Arc::<str>::from("") } }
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
pub struct Tstrata_storage_api_ThrottleRow {
pub f_0: u32,
pub f_1: i64,
pub f_2: i64,
pub f_3: i64,
}

impl Tstrata_storage_api_ThrottleRow {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_ThrottleRow { f_0: 0u32, f_1: 0i64, f_2: 0i64, f_3: 0i64 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_ThrottleRule {
pub f_0: Arc<str>,
pub f_1: u32,
pub f_2: i64,
pub f_3: i64,
pub f_4: u8,
}

impl Tstrata_storage_api_ThrottleRule {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_ThrottleRule { f_0: Arc::<str>::from(""), f_1: 0u32, f_2: 0i64, f_3: 0i64, f_4: 0u8 } }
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
pub enum __nm_Tstrata_storage_api_bulk_Phase {
C0,
C1,
C2,
C3,
C4(u64, Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_bulk_Phase { pub v: Arc<__nm_Tstrata_storage_api_bulk_Phase> }

impl Tstrata_storage_api_bulk_Phase {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_bulk_Phase { v: Arc::new(__nm_Tstrata_storage_api_bulk_Phase::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_bulk_Progress {
pub f_0: Arc<str>,
pub f_1: Tstrata_kernel_bulk_BatchSpec,
pub f_2: u64,
pub f_3: Tstrata_storage_api_bulk_Phase,
pub f_4: u64,
pub f_5: u64,
pub f_6: Arc<Vec<Arc<str>>>,
pub f_7: Arc<Vec<Arc<str>>>,
pub f_8: u64,
}

impl Tstrata_storage_api_bulk_Progress {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_bulk_Progress { f_0: Arc::<str>::from(""), f_1: Tstrata_kernel_bulk_BatchSpec { f_0: Tstrata_kernel_bulk_BulkKind { v: Arc::new(__nm_Tstrata_kernel_bulk_BulkKind::C0) }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: 0u32 }, f_2: 0u64, f_3: Tstrata_storage_api_bulk_Phase { v: Arc::new(__nm_Tstrata_storage_api_bulk_Phase::C0) }, f_4: 0u64, f_5: 0u64, f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: 0u64 } }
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
pub struct Tstrata_storage_api_jobs_ApprovalDecision {
pub f_0: u8,
pub f_1: Tstd_Option_1e1b3699,
pub f_2: Tstd_Option_ac72a09a,
pub f_3: Tstrata_types_Timestamp,
pub f_4: u8,
}

impl Tstrata_storage_api_jobs_ApprovalDecision {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_ApprovalDecision { f_0: 0u8, f_1: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_2: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_ApprovalRecord {
pub f_0: Arc<str>,
pub f_1: Arc<Vec<Arc<str>>>,
pub f_2: Tstrata_types_Timestamp,
pub f_3: Tstrata_types_Timestamp,
pub f_4: Tstd_Option_1e1b3699,
pub f_5: Tstd_Option_7baa9830,
}

impl Tstrata_storage_api_jobs_ApprovalRecord {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_ApprovalRecord { f_0: Arc::<str>::from(""), f_1: Arc::new(Vec::new()), f_2: Tstrata_types_Timestamp { f_0: 0i64 }, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_5: Tstd_Option_7baa9830 { v: Arc::new(__nm_Tstd_Option_7baa9830::C0) } } }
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
pub struct Tstrata_storage_api_jobs_ExceptionRecord {
pub f_0: Arc<str>,
pub f_1: Tstrata_storage_api_jobs_ExceptionKind,
pub f_2: Arc<str>,
pub f_3: Tstd_Option_c283ed13,
pub f_4: Tstd_Option_95a49c0d,
pub f_5: Tstd_Option_ac72a09a,
pub f_6: Tstd_Option_aee9d329,
pub f_7: Tstd_Option_dc91a3d8,
pub f_8: Tstd_Option_ac72a09a,
pub f_9: Tstd_Option_dc91a3d8,
pub f_10: Tstrata_types_Timestamp,
pub f_11: Arc<str>,
pub f_12: u8,
pub f_13: u64,
}

impl Tstrata_storage_api_jobs_ExceptionRecord {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_ExceptionRecord { f_0: Arc::<str>::from(""), f_1: Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C0) }, f_2: Arc::<str>::from(""), f_3: Tstd_Option_c283ed13 { v: Arc::new(__nm_Tstd_Option_c283ed13::C0) }, f_4: Tstd_Option_95a49c0d { v: Arc::new(__nm_Tstd_Option_95a49c0d::C0) }, f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_aee9d329 { v: Arc::new(__nm_Tstd_Option_aee9d329::C0) }, f_7: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_8: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_9: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_10: Tstrata_types_Timestamp { f_0: 0i64 }, f_11: Arc::<str>::from(""), f_12: 0u8, f_13: 0u64 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_Job {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Tstrata_storage_api_jobs_JobWork,
pub f_3: Tstrata_storage_api_jobs_JobState,
pub f_4: Tstrata_types_Timestamp,
pub f_5: Tstrata_types_Timestamp,
pub f_6: u32,
pub f_7: Tstrata_storage_api_jobs_RetryPolicy,
pub f_8: u64,
pub f_9: Tstd_Option_ac72a09a,
pub f_10: Arc<Vec<Arc<str>>>,
pub f_11: Tstd_Option_b2614e51,
pub f_12: Tstd_Option_ac72a09a,
pub f_13: u64,
}

impl Tstrata_storage_api_jobs_Job {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_Job { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C0(Tstd_Option_c283ed13 { v: Arc::new(__nm_Tstd_Option_c283ed13::C0) }, Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, 0u64, Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) }, Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }, f_3: Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: 0u32, f_7: Tstrata_storage_api_jobs_RetryPolicy { f_0: 0u32, f_1: 0i64, f_2: 0i64, f_3: 0i64 }, f_8: 0u64, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Arc::new(Vec::new()), f_11: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) }, f_12: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_13: 0u64 } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_jobs_JobChange {
C0,
C1(Tstrata_storage_api_jobs_Job),
C2(Tstrata_storage_api_jobs_Job),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_JobChange { pub v: Arc<__nm_Tstrata_storage_api_jobs_JobChange> }

impl Tstrata_storage_api_jobs_JobChange {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_JobChange { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobChange::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_jobs_JobReport {
C0,
C1(Arc<str>, u8),
C2(Tstrata_types_Timestamp),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_JobReport { pub v: Arc<__nm_Tstrata_storage_api_jobs_JobReport> }

impl Tstrata_storage_api_jobs_JobReport {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_JobReport { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobReport::C0) } }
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
pub enum __nm_Tstrata_storage_api_jobs_JobWork {
C0(Tstd_Option_c283ed13, Tstrata_types_WorkflowId, Tstd_Option_dc91a3d8, u64, Tstd_Map_7ba94ddd, Tstd_Option_1e1b3699, Tstd_Option_1e1b3699, Tstd_Option_5fb31810, Tstd_Option_ac72a09a),
C1(Arc<str>, Tstrata_types_WorkflowId, Tstrata_types_StepName, u64),
C2,
C3(Tstrata_storage_api_segment_jobs_SegmentWork),
C4(Arc<str>, Tstrata_types_Timestamp),
C5(Arc<str>, Tstrata_types_WorkflowId, Tstrata_types_StepName, u64),
C6(Arc<str>, Tstrata_types_WorkflowId, Tstrata_types_StepName, u64),
C7(Arc<str>, Arc<str>, Arc<str>, Tstd_Option_95a49c0d, Tstd_Option_ac72a09a, Tstd_Option_aee9d329),
C8(Tstrata_types_Json),
C9(Arc<str>, Tstrata_types_PrincipalId, Tstrata_types_SegmentId, Tstd_Option_1e1b3699, Tstrata_types_Json, u64),
C10(u64),
C11(Arc<str>),
C12(Arc<str>, Arc<str>),
C13(u64, Tstd_Option_e247e6e2, Tstd_Option_7793767e),
C14(Arc<str>, Tstrata_types_PrincipalId, u64, Tstrata_kernel_subject_export_ExportCursor),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_JobWork { pub v: Arc<__nm_Tstrata_storage_api_jobs_JobWork> }

impl Tstrata_storage_api_jobs_JobWork {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C0(Tstd_Option_c283ed13 { v: Arc::new(__nm_Tstd_Option_c283ed13::C0) }, Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, 0u64, Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) }, Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_Lease {
pub f_0: Tstrata_storage_api_jobs_Job,
pub f_1: u64,
pub f_2: Tstrata_types_Timestamp,
pub f_3: u8,
}

impl Tstrata_storage_api_jobs_Lease {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_Lease { f_0: Tstrata_storage_api_jobs_Job { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C0(Tstd_Option_c283ed13 { v: Arc::new(__nm_Tstd_Option_c283ed13::C0) }, Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, 0u64, Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) }, Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }, f_3: Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: 0u32, f_7: Tstrata_storage_api_jobs_RetryPolicy { f_0: 0u32, f_1: 0i64, f_2: 0i64, f_3: 0i64 }, f_8: 0u64, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Arc::new(Vec::new()), f_11: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) }, f_12: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_13: 0u64 }, f_1: 0u64, f_2: Tstrata_types_Timestamp { f_0: 0i64 }, f_3: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_NewJob {
pub f_0: Arc<str>,
pub f_1: Tstrata_storage_api_jobs_JobWork,
pub f_2: Tstrata_types_Timestamp,
pub f_3: Tstrata_storage_api_jobs_RetryPolicy,
}

impl Tstrata_storage_api_jobs_NewJob {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_NewJob { f_0: Arc::<str>::from(""), f_1: Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C0(Tstd_Option_c283ed13 { v: Arc::new(__nm_Tstd_Option_c283ed13::C0) }, Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, 0u64, Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) }, Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }, f_2: Tstrata_types_Timestamp { f_0: 0i64 }, f_3: Tstrata_storage_api_jobs_RetryPolicy { f_0: 0u32, f_1: 0i64, f_2: 0i64, f_3: 0i64 } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_RetryPolicy {
pub f_0: u32,
pub f_1: i64,
pub f_2: i64,
pub f_3: i64,
}

impl Tstrata_storage_api_jobs_RetryPolicy {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_RetryPolicy { f_0: 0u32, f_1: 0i64, f_2: 0i64, f_3: 0i64 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_RunRecord {
pub f_0: Arc<str>,
pub f_1: Tstrata_types_WorkflowId,
pub f_2: Tstd_Option_c283ed13,
pub f_3: Tstd_Option_dc91a3d8,
pub f_4: Tstrata_storage_api_jobs_RunState,
pub f_5: Tstd_Option_aee9d329,
pub f_6: u64,
pub f_7: u64,
pub f_8: Tstrata_types_PrincipalId,
pub f_9: Tstd_Option_1e1b3699,
pub f_10: Tstd_Option_1e1b3699,
pub f_11: Tstd_Map_7ba94ddd,
pub f_12: Tstrata_types_Timestamp,
pub f_13: Tstd_Option_b2614e51,
pub f_14: Tstd_Option_ac72a09a,
pub f_15: u64,
pub f_16: Tstd_Option_5fb31810,
pub f_17: Tstd_Option_83b42bd5,
}

impl Tstrata_storage_api_jobs_RunRecord {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_RunRecord { f_0: Arc::<str>::from(""), f_1: Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, f_2: Tstd_Option_c283ed13 { v: Arc::new(__nm_Tstd_Option_c283ed13::C0) }, f_3: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, f_4: Tstrata_storage_api_jobs_RunState { v: Arc::new(__nm_Tstrata_storage_api_jobs_RunState::C0) }, f_5: Tstd_Option_aee9d329 { v: Arc::new(__nm_Tstd_Option_aee9d329::C0) }, f_6: 0u64, f_7: 0u64, f_8: Tstrata_types_PrincipalId { f_0: Arc::<str>::from("") }, f_9: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_10: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_11: Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, f_12: Tstrata_types_Timestamp { f_0: 0i64 }, f_13: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) }, f_14: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_15: 0u64, f_16: Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) }, f_17: Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) } } }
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
pub struct Tstrata_storage_api_jobs_StepRecord {
pub f_0: Arc<str>,
pub f_1: u64,
pub f_2: Tstrata_types_StepName,
pub f_3: Tstrata_storage_api_jobs_StepState,
pub f_4: u32,
pub f_5: Tstd_Option_ac72a09a,
pub f_6: Arc<str>,
pub f_7: Tstd_Option_3ee93bd4,
pub f_8: Arc<Vec<Arc<str>>>,
pub f_9: Tstd_Option_80385f61,
pub f_10: Tstrata_types_Timestamp,
pub f_11: Tstd_Option_b2614e51,
}

impl Tstrata_storage_api_jobs_StepRecord {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_StepRecord { f_0: Arc::<str>::from(""), f_1: 0u64, f_2: Tstrata_types_StepName { f_0: Arc::<str>::from("") }, f_3: Tstrata_storage_api_jobs_StepState { v: Arc::new(__nm_Tstrata_storage_api_jobs_StepState::C0) }, f_4: 0u32, f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Arc::<str>::from(""), f_7: Tstd_Option_3ee93bd4 { v: Arc::new(__nm_Tstd_Option_3ee93bd4::C0) }, f_8: Arc::new(Vec::new()), f_9: Tstd_Option_80385f61 { v: Arc::new(__nm_Tstd_Option_80385f61::C0) }, f_10: Tstrata_types_Timestamp { f_0: 0i64 }, f_11: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_jobs_StepState {
C0,
C1,
C2,
C3,
C4,
C5,
C6,
}
#[derive(Clone)]
pub struct Tstrata_storage_api_jobs_StepState { pub v: Arc<__nm_Tstrata_storage_api_jobs_StepState> }

impl Tstrata_storage_api_jobs_StepState {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_jobs_StepState { v: Arc::new(__nm_Tstrata_storage_api_jobs_StepState::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_ledger_audit_Header {
pub f_0: Arc<str>,
pub f_1: Tstd_Option_ac72a09a,
pub f_2: Tstd_Option_ac72a09a,
}

impl Tstrata_storage_api_ledger_audit_Header {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_ledger_audit_Header { f_0: Arc::<str>::from(""), f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_2: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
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
pub enum __nm_Tstrata_storage_api_resident_Invalidated {
C0,
C1(Tstd_Set_b3bc1daf),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_resident_Invalidated { pub v: Arc<__nm_Tstrata_storage_api_resident_Invalidated> }

impl Tstrata_storage_api_resident_Invalidated {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_resident_Invalidated { v: Arc::new(__nm_Tstrata_storage_api_resident_Invalidated::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_schedules_AutomationPurged {
pub f_0: u64,
pub f_1: u64,
pub f_2: u64,
pub f_3: u64,
}

impl Tstrata_storage_api_schedules_AutomationPurged {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_schedules_AutomationPurged { f_0: 0u64, f_1: 0u64, f_2: 0u64, f_3: 0u64 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_schedules_AutomationRetention {
pub f_0: i64,
pub f_1: i64,
pub f_2: i64,
}

impl Tstrata_storage_api_schedules_AutomationRetention {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_schedules_AutomationRetention { f_0: 0i64, f_1: 0i64, f_2: 0i64 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_schedules_Schedule {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Tstrata_types_Timestamp,
pub f_3: u8,
pub f_4: Tstrata_types_Timestamp,
pub f_5: u64,
pub f_6: u64,
pub f_7: u64,
pub f_8: Tstrata_types_Timestamp,
}

impl Tstrata_storage_api_schedules_Schedule {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_schedules_Schedule { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Tstrata_types_Timestamp { f_0: 0i64 }, f_3: 0u8, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: 0u64, f_6: 0u64, f_7: 0u64, f_8: Tstrata_types_Timestamp { f_0: 0i64 } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_schedules_ScheduleAdvance {
pub f_0: Arc<str>,
pub f_1: Tstd_Option_b2614e51,
}

impl Tstrata_storage_api_schedules_ScheduleAdvance {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_schedules_ScheduleAdvance { f_0: Arc::<str>::from(""), f_1: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_schedules_ScheduleSet {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: u8,
pub f_3: Tstrata_types_Timestamp,
pub f_4: Tstd_Option_b2614e51,
}

impl Tstrata_storage_api_schedules_ScheduleSet {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_schedules_ScheduleSet { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: 0u8, f_3: Tstrata_types_Timestamp { f_0: 0i64 }, f_4: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_schedules_SetOutcome {
pub f_0: Tstrata_storage_api_schedules_Schedule,
pub f_1: Tstd_Option_2583610b,
pub f_2: u8,
}

impl Tstrata_storage_api_schedules_SetOutcome {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_schedules_SetOutcome { f_0: Tstrata_storage_api_schedules_Schedule { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Tstrata_types_Timestamp { f_0: 0i64 }, f_3: 0u8, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: 0u64, f_6: 0u64, f_7: 0u64, f_8: Tstrata_types_Timestamp { f_0: 0i64 } }, f_1: Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) }, f_2: 0u8 } }
}

#[derive(Clone)]
pub struct Tstrata_storage_api_scope_CommitScope {
pub f_0: Tstrata_storage_api_generation_Generation,
pub f_1: Tstd_Set_284063f7,
}

impl Tstrata_storage_api_scope_CommitScope {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_scope_CommitScope { f_0: Tstrata_storage_api_generation_Generation { f_0: 0u128, f_1: 0u64 }, f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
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

#[derive(Clone)]
pub enum __nm_Tstrata_storage_api_segment_jobs_SegmentWork {
C0(Tstrata_types_SegmentId, Arc<str>, u64, Tstd_Option_9c2dd50d),
C1(Tstrata_types_SegmentId, Tstrata_types_Timestamp),
C2,
C3(Arc<str>, Tstrata_types_WorkflowId, Tstrata_types_StepName, u64, Tstd_Option_1e1b3699, u32, u64),
}
#[derive(Clone)]
pub struct Tstrata_storage_api_segment_jobs_SegmentWork { pub v: Arc<__nm_Tstrata_storage_api_segment_jobs_SegmentWork> }

impl Tstrata_storage_api_segment_jobs_SegmentWork {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_storage_api_segment_jobs_SegmentWork { v: Arc::new(__nm_Tstrata_storage_api_segment_jobs_SegmentWork::C0(Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, Arc::<str>::from(""), 0u64, Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_3f5a2dfb {
C0(Tstrata_storage_api_jobs_Job),
C1(Arc<str>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_3f5a2dfb { pub v: Arc<__nm_Tstrata_types_Result_3f5a2dfb> }

impl Tstrata_types_Result_3f5a2dfb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C0(Tstrata_storage_api_jobs_Job { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C0(Tstd_Option_c283ed13 { v: Arc::new(__nm_Tstd_Option_c283ed13::C0) }, Tstrata_types_WorkflowId { f_0: Arc::<str>::from("") }, Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) }, 0u64, Tstd_Map_7ba94ddd { f_0: Arc::new(Vec::new()) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) }, Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }, f_3: Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) }, f_4: Tstrata_types_Timestamp { f_0: 0i64 }, f_5: Tstrata_types_Timestamp { f_0: 0i64 }, f_6: 0u32, f_7: Tstrata_storage_api_jobs_RetryPolicy { f_0: 0u32, f_1: 0i64, f_2: 0i64, f_3: 0i64 }, f_8: 0u64, f_9: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_10: Arc::new(Vec::new()), f_11: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) }, f_12: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_13: 0u64 })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_cc42cb09 {
C0(Tstrata_storage_api_ThrottleRow),
C1(i64),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_cc42cb09 { pub v: Arc<__nm_Tstrata_types_Result_cc42cb09> }

impl Tstrata_types_Result_cc42cb09 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_cc42cb09 { v: Arc::new(__nm_Tstrata_types_Result_cc42cb09::C0(Tstrata_storage_api_ThrottleRow { f_0: 0u32, f_1: 0i64, f_2: 0i64, f_3: 0i64 })) } }
}

pub fn k_strata_storage_api_AUTOMATION_STEP_RETEN_37c0603f(mut a0: u8) -> i64 {
let mut t_0: i64 = 0i64;
let mut t_1: i64 = 0i64;
let mut t_2: i64 = 0i64;
t_0 = ((777600000u64 as i64)).wrapping_add((9000000u64 as i64));
if (((((((((777600000u64 as i64)) ^ (t_0))) & ((((9000000u64 as i64)) ^ (t_0))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.storage_api.AUTOMATION_STEP_RETENTION_MS", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_1 = k_strata_storage_api_schedules_RUN_RETENTI_0d2a2421(0u8);
t_2 = (t_0).wrapping_add(t_1);
if ((((((((t_0) ^ (t_2))) & (((t_1) ^ (t_2))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.storage_api.AUTOMATION_STEP_RETENTION_MS", &*(Arc::<str>::from("i64 overflow")));
} else {
}
return t_2;
}

pub fn k_strata_storage_api_Commit_of_13ef331e(mut a0: Tstrata_types_Intent) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_types_TransitionResult) -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Tstrata_types_TransitionResult) -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit>> { k_strata_storage_api_Commit_of_13ef331e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_types_TransitionResult) -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit>>>) };
}

pub fn k_strata_storage_api_Commit_of_13ef331e_l_0(mut cp_102: Tstrata_types_Intent, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_types_TransitionResult) -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit>> {
return { let __c0 = a0; let __c1 = cp_102; (Arc::new(move |_a0: Tstrata_types_TransitionResult| -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit> { k_strata_storage_api_Commit_of_13ef331e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TransitionResult) -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit>>) };
}

pub fn k_strata_storage_api_Commit_of_13ef331e_l_1(mut cp_100: Tstrata_types_Context, mut cp_101: Tstrata_types_Intent, mut a0: Tstrata_types_TransitionResult) -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit> {
return { let __c0 = a0; let __c1 = cp_100; let __c2 = cp_101; (Arc::new(move |_a0: Tstd_Option_e0e5a386| -> Tstrata_storage_api_Commit { k_strata_storage_api_Commit_of_13ef331e_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit>) };
}

pub fn k_strata_storage_api_Commit_of_13ef331e_l_2(mut cp_3: Tstrata_types_TransitionResult, mut cp_6: Tstrata_types_Context, mut cp_15: Tstrata_types_Intent, mut a0: Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit {
let mut t_4: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_5: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_8: Tstd_Tuple2_84c4f15d = Tstd_Tuple2_84c4f15d::__nm_zero();
let mut t_9: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_12: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_13: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_17: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_18: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_19: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_DomainEvent| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Json>);
let mut t_22: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstrata_storage_api_JournalEntry = Tstrata_storage_api_JournalEntry::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_27: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_31: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut v_35: u64 = 0u64;
let mut v_36: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_37: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut v_38: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut r_39: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_41: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_45: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_46: Arc<str> = Arc::<str>::from("");
let mut v_47: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_48: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_49: u64 = 0u64;
let mut v_50: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_51: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_52: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_53: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_54: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_55: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_56: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_57: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_59: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_60: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_61: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_62: Arc<str> = Arc::<str>::from("");
let mut v_63: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_64: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_65: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_66: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_67: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_68: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_69: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_70: u64 = 0u64;
let mut v_71: Arc<str> = Arc::<str>::from("");
let mut r_72: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_73: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_74: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_75: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_81: i64 = 0i64;
let mut t_82: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_83: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_84: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_85: u64 = 0u64;
let mut t_86: u64 = 0u64;
let mut t_87: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_89: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_90: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_92: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_93: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_94: Tstrata_storage_api_IdempotencyEntry = Tstrata_storage_api_IdempotencyEntry::__nm_zero();
let mut r_95: Tstd_Option_1b8817ab = Tstd_Option_1b8817ab::__nm_zero();
let mut t_96: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_97: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>> = Arc::new(Vec::new());
let mut t_98: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_99: Arc<Vec<Tstrata_storage_api_AuditEntry>> = Arc::new(Vec::new());
t_4 = cp_3.f_0.clone();
t_5 = t_4.f_0.clone();
t_7 = cp_6.f_3.clone();
t_8 = k_strata_storage_api_jobs_trigger_intake_01072c8e_u(t_5, cp_3.clone(), t_7);
t_9 = cp_3.f_0.clone();
t_10 = cp_3.f_1.clone();
t_11 = t_4.f_0.clone();
t_12 = t_4.f_1.clone();
t_13 = t_4.f_2.clone();
t_14 = k_strata_kernel_KERNEL_VERSION_c6794c35(0u8);
t_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_17 = Tstrata_types_Context { f_5: t_16, ..cp_6.clone() };
t_18 = cp_3.f_0.clone();
t_19 = k_strata_kernel_json_types_StateDelta_dd5845ed(t_18);
t_20 = k_strata_kernel_canon_hash_of_d98d0076(t_19);
t_21 = { (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstrata_types_Json { k_strata_kernel_json_types_DomainEvent_e14cbdaf(_a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Json>) };
t_22 = cp_3.f_1.clone();
t_23 = k_strata_kernel_json_array_e471e8c0_u(t_21, t_22);
t_24 = k_strata_kernel_canon_hash_of_d98d0076(t_23);
t_25 = Tstrata_storage_api_JournalEntry { f_0: t_11, f_1: t_12, f_2: t_13, f_3: t_14, f_4: cp_15.clone(), f_5: t_17, f_6: t_20, f_7: t_24 };
t_26 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_27 = cp_3.f_1.clone();
t_28 = cp_3.f_2.clone();
t_29 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.storage_api.Commit.of");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Effect::C0(__f0) => {
v_35 = __f0.clone();
r_39 = t_30;
}
__nm_Tstrata_types_Effect::C1(__f0) => {
v_36 = __f0.clone();
r_39 = { let mut __t = t_30; let __v = v_36; __nm_push("strata.storage_api.Commit.of", &mut __t, __v); __t };
}
__nm_Tstrata_types_Effect::C2(__f0) => {
v_37 = __f0.clone();
r_39 = t_30;
}
__nm_Tstrata_types_Effect::C3(__f0) => {
v_38 = __f0.clone();
r_39 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_39;
t_32 = (t_32).wrapping_add(1u64);
}
t_40 = t_30;
t_42 = 0u64;
t_43 = (t_27.len() as u64);
'l_L_44: loop {
__nm_tick("strata.storage_api.Commit.of");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_27[__nm_ix(t_42)].clone();
t_45 = t_41.f_6.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_46 = __f0.clone();
r_72 = t_40;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_72 = t_40;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_72 = { let mut __t = t_40; let __v = v_50; __nm_push("strata.storage_api.Commit.of", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_52 = __f0.clone();
r_72 = t_40;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_53 = __f0.clone();
v_54 = __f1.clone();
v_55 = __f2.clone();
r_72 = t_40;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_56 = __f0.clone();
r_72 = t_40;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
r_72 = t_40;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
v_62 = __f2.clone();
r_72 = t_40;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
v_65 = __f2.clone();
v_66 = __f3.clone();
v_67 = __f4.clone();
v_68 = __f5.clone();
v_69 = __f6.clone();
v_70 = __f7.clone();
v_71 = __f8.clone();
r_72 = t_40;
}
_ => {
__nm_trap();
}
}
}
t_40 = r_72;
t_42 = (t_42).wrapping_add(1u64);
}
t_73 = k_std_set_of_array_c128c3e2_u(t_26, t_40);
t_74 = k_std_set_elements_46e3272e(t_73);
t_75 = cp_6.f_6.clone();
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_95 = Tstd_Option_1b8817ab { v: Arc::new(__nm_Tstd_Option_1b8817ab::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_76 = __f0.clone();
t_77 = k_strata_storage_api_idempotency_scope_for_45c69413_u(cp_15.clone(), cp_6.clone());
t_78 = k_strata_kernel_json_types_Intent_361e77d9(cp_15.clone());
t_79 = k_strata_kernel_canon_hash_of_d98d0076(t_78);
t_80 = cp_6.f_3.clone();
t_81 = k_strata_storage_api_idempotency_retention_3b3613fe_u(cp_15.clone(), cp_6.clone());
t_82 = t_4.f_0.clone();
t_83 = t_4.f_1.clone();
t_84 = t_4.f_2.clone();
t_85 = t_4.f_3.clone();
t_86 = t_4.f_4.clone();
t_87 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_88 = Tstrata_types_StateDelta { f_0: t_82, f_1: t_83, f_2: t_84, f_3: t_85, f_4: t_86, f_5: t_87 };
t_89 = Arc::new(Vec::<Tstrata_types_DomainEvent>::new());
t_90 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_91 = cp_3.f_3.clone();
t_92 = cp_3.f_4.clone();
t_93 = Tstrata_types_TransitionResult { f_0: t_88, f_1: t_89, f_2: t_90, f_3: t_91, f_4: t_92 };
t_94 = Tstrata_storage_api_IdempotencyEntry { f_0: t_77, f_1: v_76, f_2: t_79, f_3: t_80, f_4: t_81, f_5: t_93 };
r_95 = Tstd_Option_1b8817ab { v: Arc::new(__nm_Tstd_Option_1b8817ab::C1(t_94)) };
}
_ => {
__nm_trap();
}
}
}
t_96 = t_8.f_0.clone();
t_97 = t_8.f_1.clone();
t_98 = cp_3.f_0.clone();
t_99 = k_strata_storage_api_ledger_audit_lines_5f5a750f_u(cp_15, cp_6, t_98);
return Tstrata_storage_api_Commit { f_0: t_9, f_1: t_10, f_2: t_25, f_3: t_74, f_4: r_95, f_5: t_96, f_6: t_97, f_7: t_99, f_8: a0 };
}

pub fn k_strata_storage_api_Commit_of_13ef331e_u(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_TransitionResult, mut a3: Tstd_Option_e0e5a386) -> Tstrata_storage_api_Commit {
let mut t_0: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_1: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_2: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_3: Tstd_Tuple2_84c4f15d = Tstd_Tuple2_84c4f15d::__nm_zero();
let mut t_4: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_7: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_8: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: Tstrata_types_Context = Tstrata_types_Context::__nm_zero();
let mut t_12: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_DomainEvent| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Json>);
let mut t_16: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_storage_api_JournalEntry = Tstrata_storage_api_JournalEntry::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_21: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut v_29: u64 = 0u64;
let mut v_30: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_31: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut v_32: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut r_33: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_35: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_39: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut v_41: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_42: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_43: u64 = 0u64;
let mut v_44: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_45: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_46: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_47: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_48: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_49: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_50: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_51: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_52: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_53: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_54: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_55: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_56: Arc<str> = Arc::<str>::from("");
let mut v_57: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_58: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_59: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_60: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_61: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_62: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_63: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_64: u64 = 0u64;
let mut v_65: Arc<str> = Arc::<str>::from("");
let mut r_66: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_67: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_68: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_69: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_75: i64 = 0i64;
let mut t_76: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_77: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_78: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut t_81: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_82: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_83: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_84: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_85: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_86: Tstrata_types_Output = Tstrata_types_Output::__nm_zero();
let mut t_87: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_88: Tstrata_storage_api_IdempotencyEntry = Tstrata_storage_api_IdempotencyEntry::__nm_zero();
let mut r_89: Tstd_Option_1b8817ab = Tstd_Option_1b8817ab::__nm_zero();
let mut t_90: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>> = Arc::new(Vec::new());
let mut t_92: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_93: Arc<Vec<Tstrata_storage_api_AuditEntry>> = Arc::new(Vec::new());
t_0 = a2.f_0.clone();
t_1 = t_0.f_0.clone();
t_2 = a1.f_3.clone();
t_3 = k_strata_storage_api_jobs_trigger_intake_01072c8e_u(t_1, a2.clone(), t_2);
t_4 = a2.f_0.clone();
t_5 = a2.f_1.clone();
t_6 = t_0.f_0.clone();
t_7 = t_0.f_1.clone();
t_8 = t_0.f_2.clone();
t_9 = k_strata_kernel_KERNEL_VERSION_c6794c35(0u8);
t_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_11 = Tstrata_types_Context { f_5: t_10, ..a1.clone() };
t_12 = a2.f_0.clone();
t_13 = k_strata_kernel_json_types_StateDelta_dd5845ed(t_12);
t_14 = k_strata_kernel_canon_hash_of_d98d0076(t_13);
t_15 = { (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstrata_types_Json { k_strata_kernel_json_types_DomainEvent_e14cbdaf(_a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstrata_types_Json>) };
t_16 = a2.f_1.clone();
t_17 = k_strata_kernel_json_array_e471e8c0_u(t_15, t_16);
t_18 = k_strata_kernel_canon_hash_of_d98d0076(t_17);
t_19 = Tstrata_storage_api_JournalEntry { f_0: t_6, f_1: t_7, f_2: t_8, f_3: t_9, f_4: a0.clone(), f_5: t_11, f_6: t_14, f_7: t_18 };
t_20 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_21 = a2.f_1.clone();
t_22 = a2.f_2.clone();
t_23 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.storage_api.Commit.of");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Effect::C0(__f0) => {
v_29 = __f0.clone();
r_33 = t_24;
}
__nm_Tstrata_types_Effect::C1(__f0) => {
v_30 = __f0.clone();
r_33 = { let mut __t = t_24; let __v = v_30; __nm_push("strata.storage_api.Commit.of", &mut __t, __v); __t };
}
__nm_Tstrata_types_Effect::C2(__f0) => {
v_31 = __f0.clone();
r_33 = t_24;
}
__nm_Tstrata_types_Effect::C3(__f0) => {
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
t_34 = t_24;
t_36 = 0u64;
t_37 = (t_21.len() as u64);
'l_L_38: loop {
__nm_tick("strata.storage_api.Commit.of");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_21[__nm_ix(t_36)].clone();
t_39 = t_35.f_6.clone();
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_40 = __f0.clone();
r_66 = t_34;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
r_66 = t_34;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
r_66 = { let mut __t = t_34; let __v = v_44; __nm_push("strata.storage_api.Commit.of", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_46 = __f0.clone();
r_66 = t_34;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_66 = t_34;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_50 = __f0.clone();
r_66 = t_34;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
v_53 = __f2.clone();
r_66 = t_34;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
v_56 = __f2.clone();
r_66 = t_34;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
v_59 = __f2.clone();
v_60 = __f3.clone();
v_61 = __f4.clone();
v_62 = __f5.clone();
v_63 = __f6.clone();
v_64 = __f7.clone();
v_65 = __f8.clone();
r_66 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_66;
t_36 = (t_36).wrapping_add(1u64);
}
t_67 = k_std_set_of_array_c128c3e2_u(t_20, t_34);
t_68 = k_std_set_elements_46e3272e(t_67);
t_69 = a1.f_6.clone();
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_89 = Tstd_Option_1b8817ab { v: Arc::new(__nm_Tstd_Option_1b8817ab::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_70 = __f0.clone();
t_71 = k_strata_storage_api_idempotency_scope_for_45c69413_u(a0.clone(), a1.clone());
t_72 = k_strata_kernel_json_types_Intent_361e77d9(a0.clone());
t_73 = k_strata_kernel_canon_hash_of_d98d0076(t_72);
t_74 = a1.f_3.clone();
t_75 = k_strata_storage_api_idempotency_retention_3b3613fe_u(a0.clone(), a1.clone());
t_76 = t_0.f_0.clone();
t_77 = t_0.f_1.clone();
t_78 = t_0.f_2.clone();
t_79 = t_0.f_3.clone();
t_80 = t_0.f_4.clone();
t_81 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_82 = Tstrata_types_StateDelta { f_0: t_76, f_1: t_77, f_2: t_78, f_3: t_79, f_4: t_80, f_5: t_81 };
t_83 = Arc::new(Vec::<Tstrata_types_DomainEvent>::new());
t_84 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_85 = a2.f_3.clone();
t_86 = a2.f_4.clone();
t_87 = Tstrata_types_TransitionResult { f_0: t_82, f_1: t_83, f_2: t_84, f_3: t_85, f_4: t_86 };
t_88 = Tstrata_storage_api_IdempotencyEntry { f_0: t_71, f_1: v_70, f_2: t_73, f_3: t_74, f_4: t_75, f_5: t_87 };
r_89 = Tstd_Option_1b8817ab { v: Arc::new(__nm_Tstd_Option_1b8817ab::C1(t_88)) };
}
_ => {
__nm_trap();
}
}
}
t_90 = t_3.f_0.clone();
t_91 = t_3.f_1.clone();
t_92 = a2.f_0.clone();
t_93 = k_strata_storage_api_ledger_audit_lines_5f5a750f_u(a0, a1, t_92);
return Tstrata_storage_api_Commit { f_0: t_4, f_1: t_5, f_2: t_19, f_3: t_68, f_4: r_89, f_5: t_90, f_6: t_91, f_7: t_93, f_8: a3 };
}

pub fn k_strata_storage_api_IDEMPOTENCY_RETENTION_b7e2d85d(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_storage_api_MAX_IDEMPOTENCY_KEY_L_148d031f(mut a0: u8) -> Big {
return Big::S(255i64);
}

pub fn k_strata_storage_api_OPERATION_RETENTION_M_3bbca393(mut a0: u8) -> i64 {
return (604800000u64 as i64);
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

pub fn k_strata_storage_api_archive_holds_files_d7c8638e(mut a0: Tstrata_types_FieldType) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_2: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_4: u64 = 0u64;
let mut v_5: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_6: u8 = 0u8;
let mut tcp_a0: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
'l_tail: loop {
__nm_tick("strata.storage_api.archive.holds_files");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C1 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C2 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C3 => {
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_6 = 0u8;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_2 = __f0.clone();
tcp_a0 = v_2;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
v_5 = __f2.clone();
r_6 = 1u8;
}
__nm_Tstrata_types_FieldType::C7 => {
r_6 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_6;
}
}

pub fn k_strata_storage_api_archive_refusal_d4d573f3(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> Tstd_Option_ac72a09a>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> Tstd_Option_ac72a09a> { k_strata_storage_api_archive_refusal_d4d573f3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> Tstd_Option_ac72a09a>>) };
}

pub fn k_strata_storage_api_archive_refusal_d4d573f3_l_0(mut cp_131: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_RetentionRule) -> Tstd_Option_ac72a09a> {
return { let __c0 = cp_131; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_RetentionRule| -> Tstd_Option_ac72a09a { k_strata_storage_api_archive_refusal_d4d573f3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RetentionRule) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_storage_api_archive_refusal_d4d573f3_l_1(mut cp_3: Tstrata_types_TenantSchema, mut cp_5: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_RetentionRule) -> Tstd_Option_ac72a09a {
let mut t_2: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_6: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_10: u32 = 0u32;
let mut t_11: u8 = 0u8;
let mut t_12: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_14: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_15: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: u8 = 0u8;
let mut r_21: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_22: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_23: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_24: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_25: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut r_28: u8 = 0u8;
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_33: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_34: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_35: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_39: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_40: u8 = 0u8;
let mut r_41: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_42: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_43: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_44: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_45: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_47: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_48: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut t_52: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_53: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_55: u8 = 0u8;
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut r_57: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_58: Arc<str> = Arc::<str>::from("");
let mut r_59: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_60: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_61: Tstd_Option_7b16449a = Tstd_Option_7b16449a::__nm_zero();
let mut t_62: Tstd_Option_7b16449a = Tstd_Option_7b16449a::__nm_zero();
let mut t_63: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut v_67: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut r_68: Tstd_Option_7b16449a = Tstd_Option_7b16449a::__nm_zero();
let mut t_69: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_70: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_71: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_72: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: u32 = 0u32;
let mut t_75: u32 = 0u32;
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: u32 = 0u32;
let mut t_80: Big = Big::default();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: u32 = 0u32;
let mut t_83: Big = Big::default();
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut r_90: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_91: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_92: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_93: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut r_105: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut r_111: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_112: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut r_119: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_120: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_121: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Arc<str> = Arc::<str>::from("");
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Arc<str> = Arc::<str>::from("");
let mut r_128: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_129: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_130: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_2 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_4 = cp_3.f_1.clone();
t_6 = k_std_map_get_72d7be2b_u(t_2, t_4, cp_5.clone());
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_7 = cp_5.f_0.clone();
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" is not an object type")));
r_130 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_9 = __f0.clone();
t_10 = a0.f_0.clone();
t_11 = (((t_10) == (0u32)) as u8);
if (t_11) != 0 {
r_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("an archive rule counts at least one day"))) };
} else {
t_12 = v_9.f_2.clone();
t_13 = k_std_map_values_e3472a93(t_12);
t_14 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.storage_api.archive.refusal");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_20 = t_16.f_4.clone();
if (t_20) != 0 {
r_21 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_16)) };
} else {
r_21 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_23 = r_21;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_22 = __f0.clone();
r_23 = t_15;
}
_ => {
__nm_trap();
}
}
}
t_15 = r_23;
t_17 = (t_17).wrapping_add(1u64);
}
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_24 = v_9.f_8.clone();
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_25 = __f0.clone();
t_26 = Big::S(0i64);
t_27 = k_std_map_size_bda0d391(v_25);
r_28 = __nm_blt(t_26, t_27);
}
_ => {
__nm_trap();
}
}
}
if (r_28) != 0 {
t_29 = cp_5.f_0.clone();
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(" declares a unique set, checked against the records a decision loads")));
r_120 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_30)) };
} else {
t_31 = v_9.f_2.clone();
t_32 = k_std_map_values_e3472a93(t_31);
t_33 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_34 = t_33;
t_36 = 0u64;
t_37 = (t_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.storage_api.archive.refusal");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_39 = t_35.f_2.clone();
t_40 = k_strata_storage_api_archive_holds_files_d7c8638e(t_39);
if (t_40) != 0 {
r_41 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_35)) };
} else {
r_41 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_43 = r_41;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_42 = __f0.clone();
r_43 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_43;
t_36 = (t_36).wrapping_add(1u64);
}
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_44 = k_strata_kernel_summary_declared_36903441(cp_3.clone());
t_45 = k_std_map_entries_0733fae9(t_44);
t_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_47 = t_46;
t_49 = 0u64;
t_50 = (t_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.storage_api.archive.refusal");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_45[__nm_ix(t_49)].clone();
{ let __nm_s = t_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_52 = t_48.f_1.clone();
t_53 = t_52.f_0.clone();
t_54 = t_53.f_1.clone();
t_55 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_54, cp_5.clone());
if (t_55) != 0 {
t_56 = t_48.f_0.clone();
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_56)) };
} else {
r_57 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_59 = r_57;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_58 = __f0.clone();
r_59 = t_47;
}
_ => {
__nm_trap();
}
}
}
t_47 = r_59;
t_49 = (t_49).wrapping_add(1u64);
}
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_60 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(cp_3, cp_5.clone());
t_61 = Tstd_Option_7b16449a { v: Arc::new(__nm_Tstd_Option_7b16449a::C0) };
t_62 = t_61;
t_64 = 0u64;
t_65 = (t_60.len() as u64);
'l_L_66: loop {
__nm_tick("strata.storage_api.archive.refusal");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = t_60[__nm_ix(t_64)].clone();
{ let __nm_s = t_62.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7b16449a::C0 => {
r_68 = Tstd_Option_7b16449a { v: Arc::new(__nm_Tstd_Option_7b16449a::C1(t_63)) };
}
__nm_Tstd_Option_7b16449a::C1(__f0) => {
v_67 = __f0.clone();
r_68 = t_62;
}
_ => {
__nm_trap();
}
}
}
t_62 = r_68;
t_64 = (t_64).wrapping_add(1u64);
}
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstd_Option_7b16449a::C0 => {
t_69 = v_9.f_4.clone();
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_91 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_70 = __f0.clone();
t_71 = v_70.f_1.clone();
t_72 = a0.f_1.clone();
t_73 = k_strata_types_RetentionStart_eq_ee5b88d1_u(t_71, t_72);
t_74 = v_70.f_0.clone();
t_75 = a0.f_0.clone();
t_76 = (((t_74) <= (t_75)) as u8);
t_77 = ((t_73) & (t_76));
if (t_77) != 0 {
t_78 = cp_5.f_0.clone();
t_79 = v_70.f_0.clone();
t_80 = __nm_bofu(((t_79) as u128));
t_81 = __nm_bdec(t_80);
t_82 = a0.f_0.clone();
t_83 = __nm_bofu(((t_82) as u128));
t_84 = __nm_bdec(t_83);
t_85 = __nm_cat(&*(t_84), &*(Arc::<str>::from(" days would move it")));
t_86 = __nm_cat(&*(Arc::<str>::from(" days, before the archive rule of ")), &*(t_85));
t_87 = __nm_cat(&*(t_81), &*(t_86));
t_88 = __nm_cat(&*(Arc::<str>::from(" is deleted after ")), &*(t_87));
t_89 = __nm_cat(&*(t_78), &*(t_88));
r_90 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_89)) };
} else {
r_90 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
r_105 = r_91;
}
__nm_Tstd_Option_7b16449a::C1(__f0) => {
v_92 = __f0.clone();
t_93 = v_92.f_0.clone();
t_94 = t_93.f_0.clone();
t_95 = t_94.f_0.clone();
t_96 = v_92.f_1.clone();
t_97 = t_96.f_0.clone();
t_98 = t_97.f_0.clone();
t_99 = cp_5.f_0.clone();
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(", and a reference must find its record in the state")));
t_101 = __nm_cat(&*(Arc::<str>::from(" refers to ")), &*(t_100));
t_102 = __nm_cat(&*(t_98), &*(t_101));
t_103 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_102));
t_104 = __nm_cat(&*(t_95), &*(t_103));
r_105 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_104)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_105;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_106 = __f0.clone();
t_107 = cp_5.f_0.clone();
t_108 = __nm_cat(&*(v_106), &*(Arc::<str>::from(", which counts every record of the type and would keep counting a record moved out of the state without a commit")));
t_109 = __nm_cat(&*(Arc::<str>::from(" has the maintained summary ")), &*(t_108));
t_110 = __nm_cat(&*(t_107), &*(t_109));
r_111 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_110)) };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_111;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_112 = __f0.clone();
t_113 = cp_5.f_0.clone();
t_114 = v_112.f_0.clone();
t_115 = t_114.f_0.clone();
t_116 = __nm_cat(&*(t_115), &*(Arc::<str>::from(" holds files, whose erasure and references are found through the records loads return, which an archived record is not among")));
t_117 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_116));
t_118 = __nm_cat(&*(t_113), &*(t_117));
r_119 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_118)) };
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
r_128 = r_120;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_121 = __f0.clone();
t_122 = cp_5.f_0.clone();
t_123 = v_121.f_0.clone();
t_124 = t_123.f_0.clone();
t_125 = __nm_cat(&*(t_124), &*(Arc::<str>::from(" is unique, and uniqueness is checked against the records a decision loads, which an archived record is not among")));
t_126 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_125));
t_127 = __nm_cat(&*(t_122), &*(t_126));
r_128 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_127)) };
}
_ => {
__nm_trap();
}
}
}
r_129 = r_128;
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
return r_130;
}

pub fn k_strata_storage_api_archive_refusal_d4d573f3_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_RetentionRule) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_6: u32 = 0u32;
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_10: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_11: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_12: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut r_17: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_18: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_19: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_20: Tstd_Option_c9be13ba = Tstd_Option_c9be13ba::__nm_zero();
let mut v_21: Tstd_Map_0cc11342 = Tstd_Map_0cc11342::__nm_zero();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut r_24: u8 = 0u8;
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_29: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_30: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_31: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_36: u8 = 0u8;
let mut r_37: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_38: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_39: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_40: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_41: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_42: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_44: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_45: u64 = 0u64;
let mut t_46: u64 = 0u64;
let mut t_48: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_49: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_50: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_51: u8 = 0u8;
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut r_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_57: Tstd_Option_7b16449a = Tstd_Option_7b16449a::__nm_zero();
let mut t_58: Tstd_Option_7b16449a = Tstd_Option_7b16449a::__nm_zero();
let mut t_59: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut v_63: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut r_64: Tstd_Option_7b16449a = Tstd_Option_7b16449a::__nm_zero();
let mut t_65: Tstd_Option_477ee66a = Tstd_Option_477ee66a::__nm_zero();
let mut v_66: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut t_67: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_68: Tstrata_types_RetentionStart = Tstrata_types_RetentionStart::__nm_zero();
let mut t_69: u8 = 0u8;
let mut t_70: u32 = 0u32;
let mut t_71: u32 = 0u32;
let mut t_72: u8 = 0u8;
let mut t_73: u8 = 0u8;
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: u32 = 0u32;
let mut t_76: Big = Big::default();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: u32 = 0u32;
let mut t_79: Big = Big::default();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut r_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_87: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_88: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_89: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_90: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<str> = Arc::<str>::from("");
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut r_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut r_107: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_108: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut r_115: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_116: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_117: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut r_124: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_125: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_126: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_std_map_get_72d7be2b_u(t_0, t_1, a1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_3 = a1.f_0.clone();
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(" is not an object type")));
r_126 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_4)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_5 = __f0.clone();
t_6 = a2.f_0.clone();
t_7 = (((t_6) == (0u32)) as u8);
if (t_7) != 0 {
r_125 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("an archive rule counts at least one day"))) };
} else {
t_8 = v_5.f_2.clone();
t_9 = k_std_map_values_e3472a93(t_8);
t_10 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.storage_api.archive.refusal");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
{ let __nm_s = t_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_16 = t_12.f_4.clone();
if (t_16) != 0 {
r_17 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_12)) };
} else {
r_17 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_19 = r_17;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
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
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_20 = v_5.f_8.clone();
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstd_Option_c9be13ba::C0 => {
r_24 = 0u8;
}
__nm_Tstd_Option_c9be13ba::C1(__f0) => {
v_21 = __f0.clone();
t_22 = Big::S(0i64);
t_23 = k_std_map_size_bda0d391(v_21);
r_24 = __nm_blt(t_22, t_23);
}
_ => {
__nm_trap();
}
}
}
if (r_24) != 0 {
t_25 = a1.f_0.clone();
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" declares a unique set, checked against the records a decision loads")));
r_116 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_26)) };
} else {
t_27 = v_5.f_2.clone();
t_28 = k_std_map_values_e3472a93(t_27);
t_29 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.storage_api.archive.refusal");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
{ let __nm_s = t_30.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_35 = t_31.f_2.clone();
t_36 = k_strata_storage_api_archive_holds_files_d7c8638e(t_35);
if (t_36) != 0 {
r_37 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C1(t_31)) };
} else {
r_37 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
r_39 = r_37;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_38 = __f0.clone();
r_39 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_30 = r_39;
t_32 = (t_32).wrapping_add(1u64);
}
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_40 = k_strata_kernel_summary_declared_36903441(a0.clone());
t_41 = k_std_map_entries_0733fae9(t_40);
t_42 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_43 = t_42;
t_45 = 0u64;
t_46 = (t_41.len() as u64);
'l_L_47: loop {
__nm_tick("strata.storage_api.archive.refusal");
if ((((t_45) >= (t_46)) as u8)) != 0 {
break 'l_L_47;
} else {
}
t_44 = t_41[__nm_ix(t_45)].clone();
{ let __nm_s = t_43.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_48 = t_44.f_1.clone();
t_49 = t_48.f_0.clone();
t_50 = t_49.f_1.clone();
t_51 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_50, a1.clone());
if (t_51) != 0 {
t_52 = t_44.f_0.clone();
r_53 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_52)) };
} else {
r_53 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_55 = r_53;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_54 = __f0.clone();
r_55 = t_43;
}
_ => {
__nm_trap();
}
}
}
t_43 = r_55;
t_45 = (t_45).wrapping_add(1u64);
}
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_56 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(a0, a1.clone());
t_57 = Tstd_Option_7b16449a { v: Arc::new(__nm_Tstd_Option_7b16449a::C0) };
t_58 = t_57;
t_60 = 0u64;
t_61 = (t_56.len() as u64);
'l_L_62: loop {
__nm_tick("strata.storage_api.archive.refusal");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = t_56[__nm_ix(t_60)].clone();
{ let __nm_s = t_58.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7b16449a::C0 => {
r_64 = Tstd_Option_7b16449a { v: Arc::new(__nm_Tstd_Option_7b16449a::C1(t_59)) };
}
__nm_Tstd_Option_7b16449a::C1(__f0) => {
v_63 = __f0.clone();
r_64 = t_58;
}
_ => {
__nm_trap();
}
}
}
t_58 = r_64;
t_60 = (t_60).wrapping_add(1u64);
}
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_7b16449a::C0 => {
t_65 = v_5.f_4.clone();
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstd_Option_477ee66a::C0 => {
r_87 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_477ee66a::C1(__f0) => {
v_66 = __f0.clone();
t_67 = v_66.f_1.clone();
t_68 = a2.f_1.clone();
t_69 = k_strata_types_RetentionStart_eq_ee5b88d1_u(t_67, t_68);
t_70 = v_66.f_0.clone();
t_71 = a2.f_0.clone();
t_72 = (((t_70) <= (t_71)) as u8);
t_73 = ((t_69) & (t_72));
if (t_73) != 0 {
t_74 = a1.f_0.clone();
t_75 = v_66.f_0.clone();
t_76 = __nm_bofu(((t_75) as u128));
t_77 = __nm_bdec(t_76);
t_78 = a2.f_0.clone();
t_79 = __nm_bofu(((t_78) as u128));
t_80 = __nm_bdec(t_79);
t_81 = __nm_cat(&*(t_80), &*(Arc::<str>::from(" days would move it")));
t_82 = __nm_cat(&*(Arc::<str>::from(" days, before the archive rule of ")), &*(t_81));
t_83 = __nm_cat(&*(t_77), &*(t_82));
t_84 = __nm_cat(&*(Arc::<str>::from(" is deleted after ")), &*(t_83));
t_85 = __nm_cat(&*(t_74), &*(t_84));
r_86 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_85)) };
} else {
r_86 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_87 = r_86;
}
_ => {
__nm_trap();
}
}
}
r_101 = r_87;
}
__nm_Tstd_Option_7b16449a::C1(__f0) => {
v_88 = __f0.clone();
t_89 = v_88.f_0.clone();
t_90 = t_89.f_0.clone();
t_91 = t_90.f_0.clone();
t_92 = v_88.f_1.clone();
t_93 = t_92.f_0.clone();
t_94 = t_93.f_0.clone();
t_95 = a1.f_0.clone();
t_96 = __nm_cat(&*(t_95), &*(Arc::<str>::from(", and a reference must find its record in the state")));
t_97 = __nm_cat(&*(Arc::<str>::from(" refers to ")), &*(t_96));
t_98 = __nm_cat(&*(t_94), &*(t_97));
t_99 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_98));
t_100 = __nm_cat(&*(t_91), &*(t_99));
r_101 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_100)) };
}
_ => {
__nm_trap();
}
}
}
r_107 = r_101;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_102 = __f0.clone();
t_103 = a1.f_0.clone();
t_104 = __nm_cat(&*(v_102), &*(Arc::<str>::from(", which counts every record of the type and would keep counting a record moved out of the state without a commit")));
t_105 = __nm_cat(&*(Arc::<str>::from(" has the maintained summary ")), &*(t_104));
t_106 = __nm_cat(&*(t_103), &*(t_105));
r_107 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_106)) };
}
_ => {
__nm_trap();
}
}
}
r_115 = r_107;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_108 = __f0.clone();
t_109 = a1.f_0.clone();
t_110 = v_108.f_0.clone();
t_111 = t_110.f_0.clone();
t_112 = __nm_cat(&*(t_111), &*(Arc::<str>::from(" holds files, whose erasure and references are found through the records loads return, which an archived record is not among")));
t_113 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_112));
t_114 = __nm_cat(&*(t_109), &*(t_113));
r_115 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_114)) };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_115;
}
r_124 = r_116;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_117 = __f0.clone();
t_118 = a1.f_0.clone();
t_119 = v_117.f_0.clone();
t_120 = t_119.f_0.clone();
t_121 = __nm_cat(&*(t_120), &*(Arc::<str>::from(" is unique, and uniqueness is checked against the records a decision loads, which an archived record is not among")));
t_122 = __nm_cat(&*(Arc::<str>::from(".")), &*(t_121));
t_123 = __nm_cat(&*(t_118), &*(t_122));
r_124 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_123)) };
}
_ => {
__nm_trap();
}
}
}
r_125 = r_124;
}
r_126 = r_125;
}
_ => {
__nm_trap();
}
}
}
return r_126;
}

pub fn k_strata_storage_api_archive_schema_refusa_a7146653(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_cec3d85d>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_cec3d85d>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a> { k_strata_storage_api_archive_schema_refusa_a7146653_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_cec3d85d>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a>>) };
}

pub fn k_strata_storage_api_archive_schema_refusa_a7146653_l_0(mut cp_176: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstd_Tuple2_cec3d85d>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a> {
return { let __c0 = cp_176; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_SchemaChange>>| -> Tstd_Option_ac72a09a { k_strata_storage_api_archive_schema_refusa_a7146653_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_storage_api_archive_schema_refusa_a7146653_l_1(mut cp_13: Tstrata_types_TenantSchema, mut cp_144: Arc<Vec<Tstd_Tuple2_cec3d85d>>, mut a0: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a {
let mut t_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_4: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_11: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_15: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_16: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_18: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_20: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_21: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_22: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_23: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut x_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut r_33: Tstd_Option_1e3db3cc = Tstd_Option_1e3db3cc::__nm_zero();
let mut r_34: Tstd_Option_1e3db3cc = Tstd_Option_1e3db3cc::__nm_zero();
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_40: u8 = 0u8;
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_42: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_47: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_49: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_50: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_51: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_52: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_53: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_54: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_55: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_56: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_57: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_58: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_59: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_60: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_61: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_62: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_63: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_64: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_65: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_66: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_68: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_69: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_74: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_75: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_76: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_77: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_78: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_79: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_80: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_81: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_82: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_96: u8 = 0u8;
let mut t_97: u8 = 0u8;
let mut t_98: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut r_99: Tstd_Option_1e3db3cc = Tstd_Option_1e3db3cc::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_101: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_102: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_103: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_104: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_105: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_106: Arc<str> = Arc::<str>::from("");
let mut v_107: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_108: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_109: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_110: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_111: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_113: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_114: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_115: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_119: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_120: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_121: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_122: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_128: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_129: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_131: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_135: Arc<str> = Arc::<str>::from("");
let mut v_136: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_137: Arc<str> = Arc::<str>::from("");
let mut v_138: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_139: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_140: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_141: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_142: Tstd_Option_1e3db3cc = Tstd_Option_1e3db3cc::__nm_zero();
let mut v_143: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut t_145: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_146: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_147: Tstd_Tuple2_cec3d85d = Tstd_Tuple2_cec3d85d::__nm_zero();
let mut t_148: u64 = 0u64;
let mut t_149: u64 = 0u64;
let mut t_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_153: u8 = 0u8;
let mut t_154: u64 = 0u64;
let mut t_155: u8 = 0u8;
let mut t_156: u8 = 0u8;
let mut t_157: u64 = 0u64;
let mut r_158: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_159: u64 = 0u64;
let mut r_160: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_161: u64 = 0u64;
let mut t_162: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Big = Big::default();
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut r_172: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_173: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_174: Arc<str> = Arc::<str>::from("");
let mut r_175: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_2 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.storage_api.archive.schema_refusal");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_14 = cp_13.f_1.clone();
t_15 = k_std_map_get_72d7be2b_u(t_12, t_14, v_10.clone());
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_34 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_16 = __f0.clone();
t_17 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_18 = v_16.f_2.clone();
t_19 = v_11.f_0.clone();
x_20 = k_std_map_get_57f6cd71_u(t_17, t_18, t_19);
{ let __nm_s = x_20;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_21 = __f0.clone();
t_22 = v_21.f_2.clone();
t_23 = v_11.f_2.clone();
t_24 = k_strata_types_FieldType_eq_ed28b960_u(t_22, t_23);
r_25 = ((t_24) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = v_11.f_4.clone();
t_28 = ((x_26) | (t_27));
if (t_28) != 0 {
t_29 = v_11.f_0.clone();
t_30 = t_29.f_0.clone();
t_31 = __nm_cat(&*(Arc::<str>::from("redefining ")), &*(t_30));
t_32 = Tstd_Tuple2_883c9672 { f_0: v_10, f_1: t_31 };
r_33 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_32)) };
} else {
r_33 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
r_142 = r_34;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_35 = __f0.clone();
v_36 = __f1.clone();
v_37 = __f2.clone();
v_38 = __f3.clone();
v_39 = __f4.clone();
v_40 = __f5.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
t_43 = v_42.f_0.clone();
t_44 = __nm_cat(&*(Arc::<str>::from("removing ")), &*(t_43));
t_45 = Tstd_Tuple2_883c9672 { f_0: v_41, f_1: t_44 };
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_45)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_50 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_53 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_54 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_55 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_56 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_57 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_58 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_59 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_60 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_61 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_62 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_63 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_64 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_65 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_66 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
t_69 = v_68.f_0.clone();
t_70 = t_69.f_0.clone();
t_71 = __nm_cat(&*(Arc::<str>::from("declaring the unique set ")), &*(t_70));
t_72 = Tstd_Tuple2_883c9672 { f_0: v_67, f_1: t_71 };
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_72)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_73 = __f0.clone();
v_74 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_75 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_76 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_77 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_78 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_79 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_80 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_81 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_82 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_85 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_88 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_91 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_94 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_95 = __f0.clone();
v_96 = __f1.clone();
t_97 = ((v_96) ^ (1u8));
if (t_97) != 0 {
t_98 = Tstd_Tuple2_883c9672 { f_0: v_95, f_1: Arc::<str>::from("removing it without deleting its records") };
r_99 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_98)) };
} else {
r_99 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
r_142 = r_99;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_100 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_101 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_102 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_103 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_104 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_105 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_106 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_107 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_108 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_109 = __f0.clone();
v_110 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_111 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_112 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_113 = __f0.clone();
v_114 = __f1.clone();
v_115 = __f2.clone();
t_116 = v_114.f_0.clone();
t_117 = __nm_cat(&*(Arc::<str>::from("renaming ")), &*(t_116));
t_118 = Tstd_Tuple2_883c9672 { f_0: v_113, f_1: t_117 };
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_118)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
v_121 = __f2.clone();
v_122 = __f3.clone();
t_123 = v_120.f_0.clone();
t_124 = __nm_cat(&*(Arc::<str>::from("moving ")), &*(t_123));
t_125 = Tstd_Tuple2_883c9672 { f_0: v_119, f_1: t_124 };
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_125)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_126 = __f0.clone();
v_127 = __f1.clone();
v_128 = __f2.clone();
v_129 = __f3.clone();
v_130 = __f4.clone();
v_131 = __f5.clone();
t_132 = v_127.f_0.clone();
t_133 = __nm_cat(&*(Arc::<str>::from("retyping ")), &*(t_132));
t_134 = Tstd_Tuple2_883c9672 { f_0: v_126, f_1: t_133 };
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_134)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_135 = __f0.clone();
v_136 = __f1.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_137 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_138 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_139 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_140 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_141 = __f0.clone();
r_142 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_142;
match &*__nm_s.v {
__nm_Tstd_Option_1e3db3cc::C0 => {
r_173 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_1e3db3cc::C1(__f0) => {
v_143 = __f0.clone();
t_145 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_146 = t_145;
t_148 = 0u64;
t_149 = (cp_144.len() as u64);
'l_L_150: loop {
__nm_tick("strata.storage_api.archive.schema_refusal");
if ((((t_148) >= (t_149)) as u8)) != 0 {
break 'l_L_150;
} else {
}
t_147 = cp_144[__nm_ix(t_148)].clone();
{ let __nm_s = t_146.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
t_151 = t_147.f_0.clone();
t_152 = v_143.f_0.clone();
t_153 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_151, t_152);
t_154 = t_147.f_1.clone();
t_155 = (((0u64) < (t_154)) as u8);
t_156 = ((t_153) & (t_155));
if (t_156) != 0 {
t_157 = t_147.f_1.clone();
r_158 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_157)) };
} else {
r_158 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
r_160 = r_158;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_159 = __f0.clone();
r_160 = t_146;
}
_ => {
__nm_trap();
}
}
}
t_146 = r_160;
t_148 = (t_148).wrapping_add(1u64);
}
{ let __nm_s = t_146;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_172 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_161 = __f0.clone();
t_162 = v_143.f_0.clone();
t_163 = t_162.f_0.clone();
t_164 = __nm_bofu(((v_161) as u128));
t_165 = __nm_bdec(t_164);
t_166 = v_143.f_1.clone();
t_167 = __nm_cat(&*(t_166), &*(Arc::<str>::from(" is refused until they have left the archive")));
t_168 = __nm_cat(&*(Arc::<str>::from(" archived record(s), which keep the shape they were archived with; ")), &*(t_167));
t_169 = __nm_cat(&*(t_165), &*(t_168));
t_170 = __nm_cat(&*(Arc::<str>::from(" has ")), &*(t_169));
t_171 = __nm_cat(&*(t_163), &*(t_170));
r_172 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_171)) };
}
_ => {
__nm_trap();
}
}
}
r_173 = r_172;
}
_ => {
__nm_trap();
}
}
}
r_175 = r_173;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_174 = __f0.clone();
r_175 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_175;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_storage_api_archive_schema_refusa_a7146653_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstd_Tuple2_cec3d85d>>, mut a2: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_1: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_2: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_9: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_12: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_17: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_18: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_19: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_20: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut x_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut r_30: Tstd_Option_1e3db3cc = Tstd_Option_1e3db3cc::__nm_zero();
let mut r_31: Tstd_Option_1e3db3cc = Tstd_Option_1e3db3cc::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_36: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_37: u8 = 0u8;
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_43: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_44: Tstrata_types_ConstraintDef = Tstrata_types_ConstraintDef::__nm_zero();
let mut v_45: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_46: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_47: Tstrata_types_RoleDef = Tstrata_types_RoleDef::__nm_zero();
let mut v_48: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_49: Arc<Vec<Tstrata_types_Permission>> = Arc::new(Vec::new());
let mut v_50: Tstrata_types_PolicyDef = Tstrata_types_PolicyDef::__nm_zero();
let mut v_51: Tstrata_types_PolicyId = Tstrata_types_PolicyId::__nm_zero();
let mut v_52: Tstrata_types_WorkflowDef = Tstrata_types_WorkflowDef::__nm_zero();
let mut v_53: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_54: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut v_55: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut v_56: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut v_57: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut v_58: Tstrata_types_TriggerDef = Tstrata_types_TriggerDef::__nm_zero();
let mut v_59: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut v_60: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut v_61: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_62: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut v_63: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_65: Tstrata_types_UniqueDef = Tstrata_types_UniqueDef::__nm_zero();
let mut t_66: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_70: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_71: Tstrata_types_ConstraintId = Tstrata_types_ConstraintId::__nm_zero();
let mut v_72: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut v_73: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_74: Tstrata_types_CapabilityDef = Tstrata_types_CapabilityDef::__nm_zero();
let mut v_75: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_76: Tstrata_types_LedgerUnitDecl = Tstrata_types_LedgerUnitDecl::__nm_zero();
let mut v_77: Tstrata_types_LedgerPoolDecl = Tstrata_types_LedgerPoolDecl::__nm_zero();
let mut v_78: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_79: Tstrata_types_LedgerDefinitionRef = Tstrata_types_LedgerDefinitionRef::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstrata_types_RetentionRule = Tstrata_types_RetentionRule::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Tstrata_types_PublicationDef = Tstrata_types_PublicationDef::__nm_zero();
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_88: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_89: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_93: u8 = 0u8;
let mut t_94: u8 = 0u8;
let mut t_95: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut r_96: Tstd_Option_1e3db3cc = Tstd_Option_1e3db3cc::__nm_zero();
let mut v_97: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_98: Tstrata_types_MailTemplateDecl = Tstrata_types_MailTemplateDecl::__nm_zero();
let mut v_99: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_100: Tstrata_types_NoticeTemplateDecl = Tstrata_types_NoticeTemplateDecl::__nm_zero();
let mut v_101: Tstrata_types_TemplateId = Tstrata_types_TemplateId::__nm_zero();
let mut v_102: Tstrata_types_TokenDecl = Tstrata_types_TokenDecl::__nm_zero();
let mut v_103: Arc<str> = Arc::<str>::from("");
let mut v_104: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_105: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_107: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut v_108: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_109: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_110: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_111: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_117: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_118: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_119: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_123: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_124: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_125: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_127: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_128: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut v_132: Arc<str> = Arc::<str>::from("");
let mut v_133: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_134: Arc<str> = Arc::<str>::from("");
let mut v_135: Tstrata_types_HoldRule = Tstrata_types_HoldRule::__nm_zero();
let mut v_136: Tstrata_types_HoldRuleId = Tstrata_types_HoldRuleId::__nm_zero();
let mut v_137: Tstrata_types_SeparationDef = Tstrata_types_SeparationDef::__nm_zero();
let mut v_138: Tstrata_types_SeparationId = Tstrata_types_SeparationId::__nm_zero();
let mut r_139: Tstd_Option_1e3db3cc = Tstd_Option_1e3db3cc::__nm_zero();
let mut v_140: Tstd_Tuple2_883c9672 = Tstd_Tuple2_883c9672::__nm_zero();
let mut t_141: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_142: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_143: Tstd_Tuple2_cec3d85d = Tstd_Tuple2_cec3d85d::__nm_zero();
let mut t_144: u64 = 0u64;
let mut t_145: u64 = 0u64;
let mut t_147: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_148: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_149: u8 = 0u8;
let mut t_150: u64 = 0u64;
let mut t_151: u8 = 0u8;
let mut t_152: u8 = 0u8;
let mut t_153: u64 = 0u64;
let mut r_154: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_155: u64 = 0u64;
let mut r_156: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_157: u64 = 0u64;
let mut t_158: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Big = Big::default();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut r_168: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_169: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_170: Arc<str> = Arc::<str>::from("");
let mut r_171: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_1 = t_0;
t_3 = 0u64;
t_4 = (a2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.storage_api.archive.schema_refusal");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
v_8 = __f0.clone();
v_9 = __f1.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_11 = a0.f_1.clone();
t_12 = k_std_map_get_72d7be2b_u(t_10, t_11, v_8.clone());
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_31 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_13 = __f0.clone();
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = v_13.f_2.clone();
t_16 = v_9.f_0.clone();
x_17 = k_std_map_get_57f6cd71_u(t_14, t_15, t_16);
{ let __nm_s = x_17;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_22 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_18 = __f0.clone();
t_19 = v_18.f_2.clone();
t_20 = v_9.f_2.clone();
t_21 = k_strata_types_FieldType_eq_ed28b960_u(t_19, t_20);
r_22 = ((t_21) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
t_24 = v_9.f_4.clone();
t_25 = ((x_23) | (t_24));
if (t_25) != 0 {
t_26 = v_9.f_0.clone();
t_27 = t_26.f_0.clone();
t_28 = __nm_cat(&*(Arc::<str>::from("redefining ")), &*(t_27));
t_29 = Tstd_Tuple2_883c9672 { f_0: v_8, f_1: t_28 };
r_30 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_29)) };
} else {
r_30 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
r_139 = r_31;
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
v_36 = __f4.clone();
v_37 = __f5.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
t_40 = v_39.f_0.clone();
t_41 = __nm_cat(&*(Arc::<str>::from("removing ")), &*(t_40));
t_42 = Tstd_Tuple2_883c9672 { f_0: v_38, f_1: t_41 };
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_42)) };
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
v_43 = __f0.clone();
v_44 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
v_47 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
v_48 = __f0.clone();
v_49 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
v_50 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
v_51 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
v_52 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
v_53 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
v_54 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
v_55 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
v_56 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
v_57 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
v_58 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
v_59 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
v_60 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
v_61 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
v_62 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
v_63 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
t_66 = v_65.f_0.clone();
t_67 = t_66.f_0.clone();
t_68 = __nm_cat(&*(Arc::<str>::from("declaring the unique set ")), &*(t_67));
t_69 = Tstd_Tuple2_883c9672 { f_0: v_64, f_1: t_68 };
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_69)) };
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
v_70 = __f0.clone();
v_71 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
v_72 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
v_73 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
v_74 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
v_75 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
v_76 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
v_77 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
v_78 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
v_79 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
v_82 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
v_85 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
v_88 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
v_89 = __f0.clone();
v_90 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
v_91 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
t_94 = ((v_93) ^ (1u8));
if (t_94) != 0 {
t_95 = Tstd_Tuple2_883c9672 { f_0: v_92, f_1: Arc::<str>::from("removing it without deleting its records") };
r_96 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_95)) };
} else {
r_96 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
r_139 = r_96;
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
v_97 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
v_98 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
v_99 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
v_100 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
v_101 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
v_102 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
v_103 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
v_104 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
v_105 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
v_106 = __f0.clone();
v_107 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
v_108 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
v_109 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
v_112 = __f2.clone();
t_113 = v_111.f_0.clone();
t_114 = __nm_cat(&*(Arc::<str>::from("renaming ")), &*(t_113));
t_115 = Tstd_Tuple2_883c9672 { f_0: v_110, f_1: t_114 };
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_115)) };
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
v_116 = __f0.clone();
v_117 = __f1.clone();
v_118 = __f2.clone();
v_119 = __f3.clone();
t_120 = v_117.f_0.clone();
t_121 = __nm_cat(&*(Arc::<str>::from("moving ")), &*(t_120));
t_122 = Tstd_Tuple2_883c9672 { f_0: v_116, f_1: t_121 };
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_122)) };
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
v_123 = __f0.clone();
v_124 = __f1.clone();
v_125 = __f2.clone();
v_126 = __f3.clone();
v_127 = __f4.clone();
v_128 = __f5.clone();
t_129 = v_124.f_0.clone();
t_130 = __nm_cat(&*(Arc::<str>::from("retyping ")), &*(t_129));
t_131 = Tstd_Tuple2_883c9672 { f_0: v_123, f_1: t_130 };
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C1(t_131)) };
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
v_132 = __f0.clone();
v_133 = __f1.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
v_134 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
v_135 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
v_136 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
v_137 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
v_138 = __f0.clone();
r_139 = Tstd_Option_1e3db3cc { v: Arc::new(__nm_Tstd_Option_1e3db3cc::C0) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_139;
match &*__nm_s.v {
__nm_Tstd_Option_1e3db3cc::C0 => {
r_169 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_1e3db3cc::C1(__f0) => {
v_140 = __f0.clone();
t_141 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
t_142 = t_141;
t_144 = 0u64;
t_145 = (a1.len() as u64);
'l_L_146: loop {
__nm_tick("strata.storage_api.archive.schema_refusal");
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = a1[__nm_ix(t_144)].clone();
{ let __nm_s = t_142.clone();
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
t_147 = t_143.f_0.clone();
t_148 = v_140.f_0.clone();
t_149 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_147, t_148);
t_150 = t_143.f_1.clone();
t_151 = (((0u64) < (t_150)) as u8);
t_152 = ((t_149) & (t_151));
if (t_152) != 0 {
t_153 = t_143.f_1.clone();
r_154 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_153)) };
} else {
r_154 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
r_156 = r_154;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_155 = __f0.clone();
r_156 = t_142;
}
_ => {
__nm_trap();
}
}
}
t_142 = r_156;
t_144 = (t_144).wrapping_add(1u64);
}
{ let __nm_s = t_142;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_168 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_157 = __f0.clone();
t_158 = v_140.f_0.clone();
t_159 = t_158.f_0.clone();
t_160 = __nm_bofu(((v_157) as u128));
t_161 = __nm_bdec(t_160);
t_162 = v_140.f_1.clone();
t_163 = __nm_cat(&*(t_162), &*(Arc::<str>::from(" is refused until they have left the archive")));
t_164 = __nm_cat(&*(Arc::<str>::from(" archived record(s), which keep the shape they were archived with; ")), &*(t_163));
t_165 = __nm_cat(&*(t_161), &*(t_164));
t_166 = __nm_cat(&*(Arc::<str>::from(" has ")), &*(t_165));
t_167 = __nm_cat(&*(t_159), &*(t_166));
r_168 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_167)) };
}
_ => {
__nm_trap();
}
}
}
r_169 = r_168;
}
_ => {
__nm_trap();
}
}
}
r_171 = r_169;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_170 = __f0.clone();
r_171 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_171;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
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

pub fn k_strata_storage_api_audit_chain_audit_lin_5c7bc0fb(mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_storage_api_AuditEntry) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_storage_api_AuditEntry| -> Arc<str> { k_strata_storage_api_audit_chain_audit_lin_5c7bc0fb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_AuditEntry) -> Arc<str>>) };
}

pub fn k_strata_storage_api_audit_chain_audit_lin_5c7bc0fb_l_0(mut cp_5: Arc<str>, mut a0: Tstrata_storage_api_AuditEntry) -> Arc<str> {
let mut t_1: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_2: Big = Big::default();
let mut t_3: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<Vec<u8>> = Arc::new(Vec::new());
t_1 = Arc::new(Vec::<Big>::new());
t_2 = Big::S(0i64);
t_3 = { let mut __t = t_1; let __v = t_2; __nm_push("strata.storage_api.audit_chain.audit_link", &mut __t, __v); __t };
t_4 = k_std_unicode_encode_7dd1ca56(t_3);
t_6 = Arc::new(Vec::<Big>::new());
t_7 = Big::S(0i64);
t_8 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.storage_api.audit_chain.audit_link", &mut __t, __v); __t };
t_9 = k_std_unicode_encode_7dd1ca56(t_8);
t_10 = k_strata_storage_api_json_AuditEntry_7008a706(a0);
t_11 = k_strata_kernel_canon_canonical_json_57023ca2(t_10);
t_12 = __nm_cat(&*(t_9), &*(t_11));
t_13 = __nm_cat(&*(cp_5), &*(t_12));
t_14 = __nm_cat(&*(t_4), &*(t_13));
t_15 = __nm_cat(&*(Arc::<str>::from("strata/audit-chain/v1")), &*(t_14));
t_16 = k_std_str_bytes_33c0a508(t_15);
return k_strata_kernel_canon_hash_bytes_fa5251c7(t_16);
}

pub fn k_strata_storage_api_audit_chain_audit_lin_5c7bc0fb_u(mut a0: Arc<str>, mut a1: Tstrata_storage_api_AuditEntry) -> Arc<str> {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<Vec<u8>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.storage_api.audit_chain.audit_link", &mut __t, __v); __t };
t_3 = k_std_unicode_encode_7dd1ca56(t_2);
t_4 = Arc::new(Vec::<Big>::new());
t_5 = Big::S(0i64);
t_6 = { let mut __t = t_4; let __v = t_5; __nm_push("strata.storage_api.audit_chain.audit_link", &mut __t, __v); __t };
t_7 = k_std_unicode_encode_7dd1ca56(t_6);
t_8 = k_strata_storage_api_json_AuditEntry_7008a706(a1);
t_9 = k_strata_kernel_canon_canonical_json_57023ca2(t_8);
t_10 = __nm_cat(&*(t_7), &*(t_9));
t_11 = __nm_cat(&*(a0), &*(t_10));
t_12 = __nm_cat(&*(t_3), &*(t_11));
t_13 = __nm_cat(&*(Arc::<str>::from("strata/audit-chain/v1")), &*(t_12));
t_14 = k_std_str_bytes_33c0a508(t_13);
return k_strata_kernel_canon_hash_bytes_fa5251c7(t_14);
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

pub fn k_strata_storage_api_bulk_BATCH_KEY_RETENT_1ca92964(mut a0: u8) -> i64 {
return (2592000000u64 as i64);
}

pub fn k_strata_storage_api_bulk_Progress_batches_e267de4b(mut a0: Tstrata_storage_api_bulk_Progress) -> u64 {
let mut t_0: Tstrata_kernel_bulk_BatchSpec = Tstrata_kernel_bulk_BatchSpec::__nm_zero();
let mut x_1: u32 = 0u32;
let mut t_2: u8 = 0u8;
let mut r_3: u64 = 0u64;
let mut x_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut x_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut x_8: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut r_10: u64 = 0u64;
let mut r_11: u64 = 0u64;
t_0 = a0.f_1.clone();
x_1 = t_0.f_2.clone();
t_2 = (((x_1) == (0u32)) as u8);
if (t_2) != 0 {
__nm_fail("strata.storage_api.bulk.Progress.batches", &*(Arc::<str>::from("attempt to divide by zero")));
r_11 = r_3;
} else {
x_4 = ((x_1) as u64);
t_5 = a0.f_2.clone();
if ((((x_4) == (0u64)) as u8)) != 0 {
__nm_fail("strata.storage_api.bulk.Progress.batches", &*(Arc::<str>::from("division by zero")));
} else {
}
x_6 = ((t_5) / (x_4));
t_7 = a0.f_2.clone();
if ((((x_4) == (0u64)) as u8)) != 0 {
__nm_fail("strata.storage_api.bulk.Progress.batches", &*(Arc::<str>::from("division by zero")));
} else {
}
x_8 = ((t_7) % (x_4));
t_9 = (((x_8) > (0u64)) as u8);
if (t_9) != 0 {
r_10 = (x_6).wrapping_add(1u64);
} else {
r_10 = x_6;
}
r_11 = r_10;
}
return r_11;
}

pub fn k_strata_storage_api_bulk_batch_key_7ce58e87(mut a0: Arc<str>) -> Arc<dyn Fn(u64) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Arc<str> { k_strata_storage_api_bulk_batch_key_7ce58e87_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<str>>) };
}

pub fn k_strata_storage_api_bulk_batch_key_7ce58e87_l_0(mut cp_1: Arc<str>, mut a0: u64) -> Arc<str> {
let mut t_2: Big = Big::default();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
t_2 = __nm_bofu(((a0) as u128));
t_3 = __nm_bdec(t_2);
t_4 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_3));
t_5 = __nm_cat(&*(cp_1), &*(t_4));
return __nm_cat(&*(Arc::<str>::from("bulk:")), &*(t_5));
}

pub fn k_strata_storage_api_bulk_batch_key_7ce58e87_u(mut a0: Arc<str>, mut a1: u64) -> Arc<str> {
let mut t_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofu(((a1) as u128));
t_1 = __nm_bdec(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_1));
t_3 = __nm_cat(&*(a0), &*(t_2));
return __nm_cat(&*(Arc::<str>::from("bulk:")), &*(t_3));
}

pub fn k_strata_storage_api_bulk_commits_of_c9ae2f8c(mut a0: Arc<Vec<Tstrata_types_Intent>>) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_TransitionResult>>) -> Arc<dyn Fn(Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_TransitionResult>>) -> Arc<dyn Fn(Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>>>> { k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_TransitionResult>>) -> Arc<dyn Fn(Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>>>>>) };
}

pub fn k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_0(mut cp_76: Arc<Vec<Tstrata_types_Intent>>, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_TransitionResult>>) -> Arc<dyn Fn(Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>>>> {
return { let __c0 = cp_76; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_TransitionResult>>| -> Arc<dyn Fn(Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>>> { k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_TransitionResult>>) -> Arc<dyn Fn(Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>>>>) };
}

pub fn k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_1(mut cp_74: Arc<Vec<Tstrata_types_Intent>>, mut cp_75: Tstrata_types_Context, mut a0: Arc<Vec<Tstrata_types_TransitionResult>>) -> Arc<dyn Fn(Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>>> {
return { let __c0 = cp_74; let __c1 = a0; let __c2 = cp_75; (Arc::new(move |_a0: Tstrata_storage_api_generation_Generation| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>> { k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>>>) };
}

pub fn k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_2(mut cp_71: Arc<Vec<Tstrata_types_Intent>>, mut cp_72: Arc<Vec<Tstrata_types_TransitionResult>>, mut cp_73: Tstrata_types_Context, mut a0: Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>> {
return { let __c0 = cp_71; let __c1 = cp_72; let __c2 = a0; let __c3 = cp_73; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>> { k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>>) };
}

pub fn k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_3(mut cp_67: Arc<Vec<Tstrata_types_Intent>>, mut cp_68: Arc<Vec<Tstrata_types_TransitionResult>>, mut cp_69: Tstrata_storage_api_generation_Generation, mut cp_70: Tstrata_types_Context, mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>> {
return { let __c0 = cp_67; let __c1 = cp_68; let __c2 = cp_69; let __c3 = cp_70; let __c4 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<Vec<Tstrata_storage_api_Commit>> { k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>>>) };
}

pub fn k_strata_storage_api_bulk_commits_of_c9ae2f8c_l_4(mut cp_5: Arc<Vec<Tstrata_types_Intent>>, mut cp_7: Arc<Vec<Tstrata_types_TransitionResult>>, mut cp_14: Tstrata_storage_api_generation_Generation, mut cp_26: Tstrata_types_Context, mut cp_49: Arc<str>, mut a0: Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>> {
let mut x_6: Big = Big::default();
let mut x_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut r_10: Big = Big::default();
let mut x_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut t_16: Tstd_Tuple2_d45d7b71 = Tstd_Tuple2_d45d7b71::__nm_zero();
let mut t_17: Tstd_Tuple2_d45d7b71 = Tstd_Tuple2_d45d7b71::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Big = Big::default();
let mut x_23: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_24: Big = Big::default();
let mut x_25: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_27: Tstrata_storage_api_generation_Generation = Tstrata_storage_api_generation_Generation::__nm_zero();
let mut t_28: Tstd_Option_e0e5a386 = Tstd_Option_e0e5a386::__nm_zero();
let mut x_29: Tstrata_storage_api_Commit = Tstrata_storage_api_Commit::__nm_zero();
let mut t_30: Tstrata_storage_api_generation_Generation = Tstrata_storage_api_generation_Generation::__nm_zero();
let mut t_31: Tstrata_storage_api_generation_Generation = Tstrata_storage_api_generation_Generation::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut x_34: Tstd_Tuple2_d45d7b71 = Tstd_Tuple2_d45d7b71::__nm_zero();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut x_38: Big = Big::default();
let mut t_39: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut t_40: Big = Big::default();
let mut x_41: Tstrata_storage_api_Commit = Tstrata_storage_api_Commit::__nm_zero();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut x_45: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_46: Arc<dyn Fn(Tstrata_types_Intent) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Intent| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstrata_types_Json>);
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_48: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_51: i64 = 0i64;
let mut t_52: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_54: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_57: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_58: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut x_59: Tstrata_storage_api_IdempotencyEntry = Tstrata_storage_api_IdempotencyEntry::__nm_zero();
let mut t_60: Tstd_Option_1b8817ab = Tstd_Option_1b8817ab::__nm_zero();
let mut x_61: Tstrata_storage_api_Commit = Tstrata_storage_api_Commit::__nm_zero();
let mut t_62: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut r_66: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
x_6 = __nm_bofu((((cp_5.len() as u64)) as u128));
x_8 = __nm_bofu((((cp_7.len() as u64)) as u128));
t_9 = __nm_blt(x_6.clone(), x_8.clone());
if (t_9) != 0 {
r_10 = x_6;
} else {
r_10 = x_8.clone();
}
x_11 = r_10;
t_12 = Big::S(0i64);
t_13 = k_std_array_range_b5e8a0dd_u(t_12, x_11.clone());
t_15 = Arc::new(Vec::<Tstrata_storage_api_Commit>::new());
t_16 = Tstd_Tuple2_d45d7b71 { f_0: cp_14, f_1: t_15 };
t_17 = t_16;
t_19 = 0u64;
t_20 = (t_13.len() as u64);
'l_L_21: loop {
__nm_tick("strata.storage_api.bulk.commits_of");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_13[__nm_ix(t_19)].clone();
t_22 = __nm_bofu((((cp_5.len() as u64)) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_ble(t_22, t_18.clone())))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_23 = cp_5[__nm_ix(((__nm_btos(t_18.clone())) as u64))].clone();
t_24 = __nm_bofu((((cp_7.len() as u64)) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_ble(t_24, t_18.clone())))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_25 = cp_7[__nm_ix(((__nm_btos(t_18)) as u64))].clone();
t_27 = t_17.f_0.clone();
t_28 = Tstd_Option_e0e5a386 { v: Arc::new(__nm_Tstd_Option_e0e5a386::C1(t_27)) };
x_29 = k_strata_storage_api_Commit_of_13ef331e_u(x_23, cp_26.clone(), x_25, t_28);
t_30 = t_17.f_0.clone();
t_31 = k_strata_storage_api_generation_Generation_4dc71da0(t_30);
t_32 = t_17.f_1.clone();
t_33 = { let mut __t = t_32; let __v = x_29; __nm_push("strata.storage_api.bulk.commits_of", &mut __t, __v); __t };
t_17 = Tstd_Tuple2_d45d7b71 { f_0: t_31, f_1: t_33 };
t_19 = (t_19).wrapping_add(1u64);
}
x_34 = t_17;
t_35 = Big::S(0i64);
t_36 = __nm_blt(t_35, x_11.clone());
if (t_36) != 0 {
t_37 = Big::S(1i64);
x_38 = __nm_bsub(x_11, t_37);
t_39 = x_34.f_1.clone();
t_40 = __nm_bofu((((t_39.len() as u64)) as u128));
if (((__nm_blt(x_38.clone(), Big::S(0i64))) | (__nm_ble(t_40, x_38.clone())))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_41 = t_39[__nm_ix(((__nm_btos(x_38.clone())) as u64))].clone();
t_42 = Big::S(1i64);
t_43 = __nm_bsub(x_8, t_42);
t_44 = __nm_bofu((((cp_7.len() as u64)) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (__nm_ble(t_44, t_43.clone())))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_45 = cp_7[__nm_ix(((__nm_btos(t_43)) as u64))].clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_Intent| -> Tstrata_types_Json { k_strata_kernel_json_types_Intent_361e77d9(_a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstrata_types_Json>) };
t_47 = k_strata_kernel_json_array_d818f382_u(t_46, cp_5);
x_48 = k_strata_kernel_canon_hash_of_d98d0076(t_47);
t_50 = cp_26.f_3.clone();
t_51 = k_strata_storage_api_bulk_BATCH_KEY_RETENT_1ca92964(0u8);
t_52 = x_45.f_0.clone();
t_53 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_54 = Tstrata_types_StateDelta { f_5: t_53, ..t_52 };
t_55 = Arc::new(Vec::<Tstrata_types_DomainEvent>::new());
t_56 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_57 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_58 = Tstrata_types_TransitionResult { f_0: t_54, f_1: t_55, f_2: t_56, f_3: t_57, ..x_45 };
x_59 = Tstrata_storage_api_IdempotencyEntry { f_0: cp_49, f_1: a0, f_2: x_48, f_3: t_50, f_4: t_51, f_5: t_58 };
t_60 = Tstd_Option_1b8817ab { v: Arc::new(__nm_Tstd_Option_1b8817ab::C1(x_59)) };
x_61 = Tstrata_storage_api_Commit { f_4: t_60, ..x_41 };
t_62 = x_34.f_1.clone();
t_63 = Big::S(0i64);
t_64 = __nm_bofu((((t_62.len() as u64)) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(x_38.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), t_63.clone())) | (__nm_blt(__nm_bsub(t_64.clone(), t_63.clone()), x_38.clone())))))))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_65 = __nm_arr_slice("strata.storage_api.bulk.commits_of", t_62, ((__nm_btos(t_63)) as u64), ((__nm_btos(x_38)) as u64));
r_66 = { let mut __t = t_65; let __v = x_61; __nm_push("strata.storage_api.bulk.commits_of", &mut __t, __v); __t };
} else {
r_66 = x_34.f_1.clone();
}
return r_66;
}

pub fn k_strata_storage_api_bulk_commits_of_c9ae2f8c_u(mut a0: Arc<Vec<Tstrata_types_Intent>>, mut a1: Tstrata_types_Context, mut a2: Arc<Vec<Tstrata_types_TransitionResult>>, mut a3: Tstrata_storage_api_generation_Generation, mut a4: Arc<str>, mut a5: Arc<str>) -> Arc<Vec<Tstrata_storage_api_Commit>> {
let mut x_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut r_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut t_8: Tstd_Tuple2_d45d7b71 = Tstd_Tuple2_d45d7b71::__nm_zero();
let mut t_9: Tstd_Tuple2_d45d7b71 = Tstd_Tuple2_d45d7b71::__nm_zero();
let mut t_10: Big = Big::default();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Big = Big::default();
let mut x_15: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_16: Big = Big::default();
let mut x_17: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_18: Tstrata_storage_api_generation_Generation = Tstrata_storage_api_generation_Generation::__nm_zero();
let mut t_19: Tstd_Option_e0e5a386 = Tstd_Option_e0e5a386::__nm_zero();
let mut x_20: Tstrata_storage_api_Commit = Tstrata_storage_api_Commit::__nm_zero();
let mut t_21: Tstrata_storage_api_generation_Generation = Tstrata_storage_api_generation_Generation::__nm_zero();
let mut t_22: Tstrata_storage_api_generation_Generation = Tstrata_storage_api_generation_Generation::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut x_25: Tstd_Tuple2_d45d7b71 = Tstd_Tuple2_d45d7b71::__nm_zero();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut x_29: Big = Big::default();
let mut t_30: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut x_32: Tstrata_storage_api_Commit = Tstrata_storage_api_Commit::__nm_zero();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut x_36: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_Intent) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_Intent| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstrata_types_Json>);
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_41: i64 = 0i64;
let mut t_42: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_44: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_45: Arc<Vec<Tstrata_types_DomainEvent>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_48: Tstrata_types_TransitionResult = Tstrata_types_TransitionResult::__nm_zero();
let mut x_49: Tstrata_storage_api_IdempotencyEntry = Tstrata_storage_api_IdempotencyEntry::__nm_zero();
let mut t_50: Tstd_Option_1b8817ab = Tstd_Option_1b8817ab::__nm_zero();
let mut x_51: Tstrata_storage_api_Commit = Tstrata_storage_api_Commit::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
let mut r_56: Arc<Vec<Tstrata_storage_api_Commit>> = Arc::new(Vec::new());
x_0 = __nm_bofu((((a0.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = __nm_blt(x_0.clone(), x_1.clone());
if (t_2) != 0 {
r_3 = x_0;
} else {
r_3 = x_1.clone();
}
x_4 = r_3;
t_5 = Big::S(0i64);
t_6 = k_std_array_range_b5e8a0dd_u(t_5, x_4.clone());
t_7 = Arc::new(Vec::<Tstrata_storage_api_Commit>::new());
t_8 = Tstd_Tuple2_d45d7b71 { f_0: a3, f_1: t_7 };
t_9 = t_8;
t_11 = 0u64;
t_12 = (t_6.len() as u64);
'l_L_13: loop {
__nm_tick("strata.storage_api.bulk.commits_of");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = t_6[__nm_ix(t_11)].clone();
t_14 = __nm_bofu((((a0.len() as u64)) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_10.clone())))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_15 = a0[__nm_ix(((__nm_btos(t_10.clone())) as u64))].clone();
t_16 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_10.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_10.clone())))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_17 = a2[__nm_ix(((__nm_btos(t_10)) as u64))].clone();
t_18 = t_9.f_0.clone();
t_19 = Tstd_Option_e0e5a386 { v: Arc::new(__nm_Tstd_Option_e0e5a386::C1(t_18)) };
x_20 = k_strata_storage_api_Commit_of_13ef331e_u(x_15, a1.clone(), x_17, t_19);
t_21 = t_9.f_0.clone();
t_22 = k_strata_storage_api_generation_Generation_4dc71da0(t_21);
t_23 = t_9.f_1.clone();
t_24 = { let mut __t = t_23; let __v = x_20; __nm_push("strata.storage_api.bulk.commits_of", &mut __t, __v); __t };
t_9 = Tstd_Tuple2_d45d7b71 { f_0: t_22, f_1: t_24 };
t_11 = (t_11).wrapping_add(1u64);
}
x_25 = t_9;
t_26 = Big::S(0i64);
t_27 = __nm_blt(t_26, x_4.clone());
if (t_27) != 0 {
t_28 = Big::S(1i64);
x_29 = __nm_bsub(x_4, t_28);
t_30 = x_25.f_1.clone();
t_31 = __nm_bofu((((t_30.len() as u64)) as u128));
if (((__nm_blt(x_29.clone(), Big::S(0i64))) | (__nm_ble(t_31, x_29.clone())))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_32 = t_30[__nm_ix(((__nm_btos(x_29.clone())) as u64))].clone();
t_33 = Big::S(1i64);
t_34 = __nm_bsub(x_1, t_33);
t_35 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_36 = a2[__nm_ix(((__nm_btos(t_34)) as u64))].clone();
t_37 = { (Arc::new(move |_a0: Tstrata_types_Intent| -> Tstrata_types_Json { k_strata_kernel_json_types_Intent_361e77d9(_a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Tstrata_types_Json>) };
t_38 = k_strata_kernel_json_array_d818f382_u(t_37, a0);
x_39 = k_strata_kernel_canon_hash_of_d98d0076(t_38);
t_40 = a1.f_3.clone();
t_41 = k_strata_storage_api_bulk_BATCH_KEY_RETENT_1ca92964(0u8);
t_42 = x_36.f_0.clone();
t_43 = Arc::new(Vec::<Tstrata_types_DeltaOp>::new());
t_44 = Tstrata_types_StateDelta { f_5: t_43, ..t_42 };
t_45 = Arc::new(Vec::<Tstrata_types_DomainEvent>::new());
t_46 = Arc::new(Vec::<Tstrata_types_Effect>::new());
t_47 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_48 = Tstrata_types_TransitionResult { f_0: t_44, f_1: t_45, f_2: t_46, f_3: t_47, ..x_36 };
x_49 = Tstrata_storage_api_IdempotencyEntry { f_0: a4, f_1: a5, f_2: x_39, f_3: t_40, f_4: t_41, f_5: t_48 };
t_50 = Tstd_Option_1b8817ab { v: Arc::new(__nm_Tstd_Option_1b8817ab::C1(x_49)) };
x_51 = Tstrata_storage_api_Commit { f_4: t_50, ..x_32 };
t_52 = x_25.f_1.clone();
t_53 = Big::S(0i64);
t_54 = __nm_bofu((((t_52.len() as u64)) as u128));
if (((__nm_blt(t_53.clone(), Big::S(0i64))) | (((__nm_blt(x_29.clone(), Big::S(0i64))) | (((__nm_blt(t_54.clone(), t_53.clone())) | (__nm_blt(__nm_bsub(t_54.clone(), t_53.clone()), x_29.clone())))))))) != 0 {
__nm_fail("strata.storage_api.bulk.commits_of", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_55 = __nm_arr_slice("strata.storage_api.bulk.commits_of", t_52, ((__nm_btos(t_53)) as u64), ((__nm_btos(x_29)) as u64));
r_56 = { let mut __t = t_55; let __v = x_51; __nm_push("strata.storage_api.bulk.commits_of", &mut __t, __v); __t };
} else {
r_56 = x_25.f_1.clone();
}
return r_56;
}

pub fn k_strata_storage_api_bulk_job_scope_dba7a9bc(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("bulk-job:")), &*(a0));
}

pub fn k_strata_storage_api_changed_objects_ae2d4448(mut a0: Tstrata_types_StateDelta) -> Tstd_Set_ea0251ef {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_16: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_18: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_21: u64 = 0u64;
let mut v_22: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_23: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_24: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = a0.f_5.clone();
t_2 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.storage_api.changed_objects");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_8 = __f0.clone();
r_24 = t_3;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_9 = __f0.clone();
r_24 = t_3;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_24 = t_3;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_12 = __f0.clone();
t_13 = v_12.f_1.clone();
r_24 = { let mut __t = t_3; let __v = t_13; __nm_push("strata.storage_api.changed_objects", &mut __t, __v); __t };
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_24 = { let mut __t = t_3; let __v = v_14; __nm_push("strata.storage_api.changed_objects", &mut __t, __v); __t };
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_16 = __f0.clone();
r_24 = t_3;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_24 = t_3;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_24 = t_3;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_22 = __f0.clone();
r_24 = t_3;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_23 = __f0.clone();
r_24 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_24;
t_5 = (t_5).wrapping_add(1u64);
}
return k_std_set_of_array_d9fc5f50_u(t_0, t_3);
}

pub fn k_strata_storage_api_conformance_spec_case_6c1ec84d(mut a0: Arc<str>) -> Arc<Vec<Arc<str>>> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut x_3: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Arc<str> = Arc::<str>::from("");
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut x_8: Arc<str> = Arc::<str>::from("");
let mut x_9: Arc<str> = Arc::<str>::from("");
let mut x_10: Tstrata_types_Result_9fb7268b = Tstrata_types_Result_9fb7268b::__nm_zero();
let mut v_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_16: Arc<str> = Arc::<str>::from("");
let mut v_17: u8 = 0u8;
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut r_20: Arc<str> = Arc::<str>::from("");
let mut v_21: Arc<str> = Arc::<str>::from("");
let mut r_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut r_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_27: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut r_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_30: Arc<str> = Arc::<str>::from("");
let mut v_31: u8 = 0u8;
let mut r_32: Arc<str> = Arc::<str>::from("");
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Arc<str> = Arc::<str>::from("");
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut v_36: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut r_37: Arc<str> = Arc::<str>::from("");
let mut v_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_39: Arc<str> = Arc::<str>::from("");
let mut r_40: Arc<str> = Arc::<str>::from("");
let mut r_41: Arc<str> = Arc::<str>::from("");
let mut r_42: Arc<str> = Arc::<str>::from("");
let mut x_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<Vec<u32>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_46: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_47: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_48: u32 = 0u32;
let mut t_49: u64 = 0u64;
let mut t_50: u64 = 0u64;
let mut t_52: u8 = 0u8;
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_54: Big = Big::default();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Big = Big::default();
let mut t_57: u8 = 0u8;
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: u8 = 0u8;
let mut t_65: u8 = 0u8;
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Big = Big::default();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Big = Big::default();
let mut t_73: u64 = 0u64;
let mut r_74: Arc<str> = Arc::<str>::from("");
let mut r_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_80: Big = Big::default();
let mut t_81: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut r_84: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut x_85: Tstd_Tuple2_c0727e14 = Tstd_Tuple2_c0727e14::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: u8 = 0u8;
let mut t_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut r_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_91: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: u64 = 0u64;
let mut t_96: u64 = 0u64;
let mut t_98: u8 = 0u8;
let mut r_99: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_100: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: u8 = 0u8;
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut t_107: Big = Big::default();
let mut t_108: Big = Big::default();
let mut r_109: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_110: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_120: Arc<dyn Fn(Arc<str>) -> Arc<str>> = (Arc::new(|_p0: Arc<str>| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>);
let mut t_121: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_122: u64 = 0u64;
let mut t_123: u64 = 0u64;
let mut x_125: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_1 = Big::S(0i64);
t_2 = Big::S(0i64);
x_3 = k_strata_storage_api_conformance_spec_case_803dc55a_u(x_0, a0, t_1, t_2);
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the specification has a cases-storage-conformance section")));
r_6 = r_4;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
x_8 = k_std_str_trim_f3b21b62(x_7);
x_9 = k_strata_storage_api_conformance_spec_case_827142bc(x_8);
x_10 = k_strata_kernel_json_from_str_23ac16b2(x_9);
{ let __nm_s = x_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
v_11 = __f0.clone();
r_14 = v_11;
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
v_12 = __f0.clone();
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section is JSON")));
r_14 = r_13;
}
_ => {
__nm_trap();
}
}
}
x_15 = r_14;
{ let __nm_s = x_15;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_42 = r_16;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_17 = __f0.clone();
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_42 = r_18;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_19 = __f0.clone();
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_42 = r_20;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_21 = __f0.clone();
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_42 = r_22;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_23 = __f0.clone();
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_42 = r_24;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_27 = k_std_map_get_a108ffd7_u(t_26, v_25, Arc::<str>::from("body"));
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_41 = r_28;
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_29 = __f0.clone();
{ let __nm_s = v_29;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_40 = r_30;
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_31 = __f0.clone();
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_40 = r_32;
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_33 = __f0.clone();
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_40 = r_34;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_35 = __f0.clone();
r_40 = v_35;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_36 = __f0.clone();
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_40 = r_37;
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_38 = __f0.clone();
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("the section has a body")));
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
_ => {
__nm_trap();
}
}
}
x_43 = r_42;
t_44 = k_std_str_chars_34ebed42(x_43);
t_45 = Arc::new(Vec::<Arc<str>>::new());
t_46 = Tstd_Tuple2_c0727e14 { f_0: t_45, f_1: Arc::<str>::from("") };
t_47 = t_46;
t_49 = 0u64;
t_50 = (t_44.len() as u64);
'l_L_51: loop {
__nm_tick("strata.storage_api.conformance.spec_cases");
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_44[__nm_ix(t_49)].clone();
t_52 = (((t_48) == (10u32)) as u8);
if (t_52) != 0 {
t_53 = t_47.f_0.clone();
t_54 = Big::S(0i64);
t_55 = t_47.f_1.clone();
t_56 = __nm_bofu(((__nm_sblen(&*(t_55))) as u128));
t_57 = __nm_blt(t_54, t_56);
if (t_57) != 0 {
t_58 = t_47.f_1.clone();
t_59 = t_47.f_1.clone();
t_60 = __nm_bofu(((__nm_sblen(&*(t_59))) as u128));
t_61 = Big::S(1i64);
t_62 = __nm_bsub(t_60, t_61);
t_63 = __nm_bofu(((__nm_sblen(&*(t_58.clone()))) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (__nm_ble(t_63, t_62.clone())))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_64 = __nm_sbat(&*(t_58), ((__nm_btos(t_62)) as u64));
t_65 = (((t_64) == (13u8)) as u8);
if (t_65) != 0 {
t_66 = t_47.f_1.clone();
t_67 = Big::S(0i64);
t_68 = t_47.f_1.clone();
t_69 = __nm_bofu(((__nm_sblen(&*(t_68))) as u128));
t_70 = Big::S(1i64);
t_71 = __nm_bsub(t_69, t_70);
t_72 = __nm_bofu(((__nm_sblen(&*(t_66.clone()))) as u128));
if (((__nm_blt(t_67.clone(), Big::S(0i64))) | (((__nm_blt(t_71.clone(), Big::S(0i64))) | (((__nm_blt(t_72.clone(), t_67.clone())) | (__nm_blt(__nm_bsub(t_72.clone(), t_67.clone()), t_71.clone())))))))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_73 = (((__nm_btos(t_67.clone())) as u64)).wrapping_add(((__nm_btos(t_71.clone())) as u64));
if ((((((__nm_sbound(&*(t_66.clone()), ((__nm_btos(t_67.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_66.clone()), t_73)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_74 = __nm_sslice(&*(t_66), ((__nm_btos(t_67)) as u64), ((__nm_btos(t_71)) as u64));
} else {
r_74 = t_47.f_1.clone();
}
r_75 = r_74;
} else {
r_75 = t_47.f_1.clone();
}
t_76 = { let mut __t = t_53; let __v = r_75; __nm_push("strata.storage_api.conformance.spec_cases", &mut __t, __v); __t };
r_84 = Tstd_Tuple2_c0727e14 { f_0: t_76, f_1: Arc::<str>::from("") };
} else {
t_77 = t_47.f_0.clone();
t_78 = t_47.f_1.clone();
t_79 = Arc::new(Vec::<Big>::new());
t_80 = k_std_char_code_b1b749bb(t_48);
t_81 = { let mut __t = t_79; let __v = t_80; __nm_push("strata.storage_api.conformance.spec_cases", &mut __t, __v); __t };
t_82 = k_std_unicode_encode_7dd1ca56(t_81);
t_83 = __nm_cat(&*(t_78), &*(t_82));
r_84 = Tstd_Tuple2_c0727e14 { f_0: t_77, f_1: t_83 };
}
t_47 = r_84;
t_49 = (t_49).wrapping_add(1u64);
}
x_85 = t_47;
t_86 = x_85.f_1.clone();
t_87 = __nm_seq(&*(t_86), &*(Arc::<str>::from("")));
if (t_87) != 0 {
r_90 = x_85.f_0.clone();
} else {
t_88 = x_85.f_0.clone();
t_89 = x_85.f_1.clone();
r_90 = { let mut __t = t_88; let __v = t_89; __nm_push("strata.storage_api.conformance.spec_cases", &mut __t, __v); __t };
}
x_91 = r_90;
t_92 = Arc::new(Vec::<Arc<str>>::new());
t_93 = t_92;
t_95 = 0u64;
t_96 = (x_91.len() as u64);
'l_L_97: loop {
__nm_tick("strata.storage_api.conformance.spec_cases");
if ((((t_95) >= (t_96)) as u8)) != 0 {
break 'l_L_97;
} else {
}
t_94 = x_91[__nm_ix(t_95)].clone();
t_98 = k_std_str_starts_with_27c40306_u(t_94.clone(), Arc::<str>::from("|"));
if (t_98) != 0 {
r_99 = { let mut __t = t_93; let __v = t_94; __nm_push("strata.storage_api.conformance.spec_cases", &mut __t, __v); __t };
} else {
r_99 = t_93;
}
t_93 = r_99;
t_95 = (t_95).wrapping_add(1u64);
}
x_100 = t_93;
t_101 = __nm_bofu((((x_100.len() as u64)) as u128));
t_102 = Big::S(2i64);
t_103 = __nm_blt(t_101, t_102);
if (t_103) != 0 {
r_109 = Arc::new(Vec::<Arc<str>>::new());
} else {
t_104 = Big::S(2i64);
t_105 = __nm_bofu((((x_100.len() as u64)) as u128));
t_106 = Big::S(2i64);
t_107 = __nm_bsub(t_105, t_106);
t_108 = __nm_bofu((((x_100.len() as u64)) as u128));
if (((__nm_blt(t_104.clone(), Big::S(0i64))) | (((__nm_blt(t_107.clone(), Big::S(0i64))) | (((__nm_blt(t_108.clone(), t_104.clone())) | (__nm_blt(__nm_bsub(t_108.clone(), t_104.clone()), t_107.clone())))))))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_109 = __nm_arr_slice("strata.storage_api.conformance.spec_cases", x_100, ((__nm_btos(t_104)) as u64), ((__nm_btos(t_107)) as u64));
}
x_110 = r_109;
t_120 = { (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_storage_api_conformance_spec_case_6c1ec84d_l_111(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
t_121 = Arc::new(Vec::<Arc<str>>::new());
t_122 = 0u64;
t_123 = (x_110.len() as u64);
'l_L_124: loop {
__nm_tick("strata.storage_api.conformance.spec_cases");
if ((((t_122) >= (t_123)) as u8)) != 0 {
break 'l_L_124;
} else {
}
{ let __v = (&*(t_120.clone()))(x_110[__nm_ix(t_122)].clone()); __nm_push("strata.storage_api.conformance.spec_cases", &mut t_121, __v); }
t_122 = (t_122).wrapping_add(1u64);
}
x_125 = t_121;
return x_125;
}

pub fn k_strata_storage_api_conformance_spec_case_6c1ec84d_l_111(mut a0: Arc<str>) -> Arc<str> {
let mut x_112: Arc<str> = Arc::<str>::from("");
let mut x_113: Big = Big::default();
let mut t_114: Big = Big::default();
let mut t_115: u8 = 0u8;
let mut t_116: Big = Big::default();
let mut t_117: Big = Big::default();
let mut t_118: u64 = 0u64;
let mut r_119: Arc<str> = Arc::<str>::from("");
x_112 = k_strata_storage_api_conformance_spec_case_88b4484e(a0);
x_113 = k_std_str_find_f01bda8b_u(x_112.clone(), Arc::<str>::from("|"));
t_114 = Big::S(0i64);
t_115 = __nm_blt(x_113.clone(), t_114);
if (t_115) != 0 {
r_119 = x_112;
} else {
t_116 = Big::S(0i64);
t_117 = __nm_bofu(((__nm_sblen(&*(x_112.clone()))) as u128));
if (((__nm_blt(t_116.clone(), Big::S(0i64))) | (((__nm_blt(x_113.clone(), Big::S(0i64))) | (((__nm_blt(t_117.clone(), t_116.clone())) | (__nm_blt(__nm_bsub(t_117.clone(), t_116.clone()), x_113.clone())))))))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_118 = (((__nm_btos(t_116.clone())) as u64)).wrapping_add(((__nm_btos(x_113.clone())) as u64));
if ((((((__nm_sbound(&*(x_112.clone()), ((__nm_btos(t_116.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_112.clone()), t_118)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_119 = __nm_sslice(&*(x_112), ((__nm_btos(t_116)) as u64), ((__nm_btos(x_113)) as u64));
}
return k_std_str_trim_f3b21b62(r_119);
}

pub fn k_strata_storage_api_conformance_spec_case_803dc55a_u(mut a0: Big, mut a1: Arc<str>, mut a2: Big, mut a3: Big) -> Tstd_Option_ac72a09a {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut x_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u64 = 0u64;
let mut r_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<str> = Arc::<str>::from("");
let mut x_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut r_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut r_35: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u64 = 0u64;
let mut x_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: u8 = 0u8;
let mut r_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_44: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_45: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut tcp_a0: Big = Big::default();
let mut tcp_a1: Arc<str> = Arc::<str>::from("");
let mut tcp_a2: Big = Big::default();
let mut tcp_a3: Big = Big::default();
'l_tail: loop {
__nm_tick("strata.storage_api.conformance.spec_cases/loop0");
t_0 = __nm_blt(a2.clone(), a0.clone());
if (t_0) != 0 {
t_1 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
if (((__nm_blt(a2.clone(), Big::S(0i64))) | (__nm_ble(t_1, a2.clone())))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop0", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_2 = __nm_sbat(&*(a1.clone()), ((__nm_btos(a2.clone())) as u64));
t_3 = (((t_2) == (10u8)) as u8);
if (t_3) != 0 {
t_4 = __nm_bsub(a2.clone(), a3.clone());
t_5 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
if (((__nm_blt(a3.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), a3.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), a3.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_6 = (((__nm_btos(a3.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*(a1.clone()), ((__nm_btos(a3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a1.clone()), t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_7 = __nm_sslice(&*(a1.clone()), ((__nm_btos(a3)) as u64), ((__nm_btos(t_4)) as u64));
t_8 = Big::S(0i64);
t_9 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
t_10 = __nm_blt(t_8, t_9);
if (t_10) != 0 {
t_11 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
t_12 = Big::S(1i64);
t_13 = __nm_bsub(t_11, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_ble(t_14, t_13.clone())))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop0", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_15 = __nm_sbat(&*(x_7.clone()), ((__nm_btos(t_13)) as u64));
t_16 = (((t_15) == (13u8)) as u8);
if (t_16) != 0 {
t_17 = Big::S(0i64);
t_18 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
t_19 = Big::S(1i64);
t_20 = __nm_bsub(t_18, t_19);
t_21 = __nm_bofu(((__nm_sblen(&*(x_7.clone()))) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), t_17.clone())) | (__nm_blt(__nm_bsub(t_21.clone(), t_17.clone()), t_20.clone())))))))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_22 = (((__nm_btos(t_17.clone())) as u64)).wrapping_add(((__nm_btos(t_20.clone())) as u64));
if ((((((__nm_sbound(&*(x_7.clone()), ((__nm_btos(t_17.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_7.clone()), t_22)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_23 = __nm_sslice(&*(x_7), ((__nm_btos(t_17)) as u64), ((__nm_btos(t_20)) as u64));
} else {
r_23 = x_7;
}
r_24 = r_23;
} else {
r_24 = x_7;
}
x_25 = r_24;
t_26 = k_std_str_trim_start_50cf278d(x_25.clone());
t_27 = k_std_str_starts_with_27c40306_u(t_26, Arc::<str>::from("{\"id\":\"cases-storage-conformance\""));
if (t_27) != 0 {
r_32 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_25)) };
} else {
t_28 = Big::S(1i64);
t_29 = __nm_badd(a2.clone(), t_28);
t_30 = Big::S(1i64);
t_31 = __nm_badd(a2, t_30);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_29;
tcp_a3 = t_31;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
r_35 = r_32;
} else {
t_33 = Big::S(1i64);
t_34 = __nm_badd(a2, t_33);
tcp_a0 = a0;
tcp_a1 = a1;
tcp_a2 = t_34;
tcp_a3 = a3;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
a3 = tcp_a3;
continue 'l_tail;
}
r_45 = r_35;
} else {
t_36 = __nm_blt(a3.clone(), a0.clone());
if (t_36) != 0 {
t_37 = __nm_bsub(a0, a3.clone());
t_38 = __nm_bofu(((__nm_sblen(&*(a1.clone()))) as u128));
if (((__nm_blt(a3.clone(), Big::S(0i64))) | (((__nm_blt(t_37.clone(), Big::S(0i64))) | (((__nm_blt(t_38.clone(), a3.clone())) | (__nm_blt(__nm_bsub(t_38.clone(), a3.clone()), t_37.clone())))))))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_39 = (((__nm_btos(a3.clone())) as u64)).wrapping_add(((__nm_btos(t_37.clone())) as u64));
if ((((((__nm_sbound(&*(a1.clone()), ((__nm_btos(a3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a1.clone()), t_39)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_40 = __nm_sslice(&*(a1), ((__nm_btos(a3)) as u64), ((__nm_btos(t_37)) as u64));
t_41 = k_std_str_trim_start_50cf278d(x_40.clone());
t_42 = k_std_str_starts_with_27c40306_u(t_41, Arc::<str>::from("{\"id\":\"cases-storage-conformance\""));
if (t_42) != 0 {
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_40)) };
} else {
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_44 = r_43;
} else {
r_44 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_45 = r_44;
}
return r_45;
}
}

pub fn k_strata_storage_api_conformance_spec_case_827142bc(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
let mut tcp_a0: Arc<str> = Arc::<str>::from("");
'l_tail: loop {
__nm_tick("strata.storage_api.conformance.spec_cases/loop1");
t_0 = k_std_str_ends_with_8b272ed6_u(a0.clone(), Arc::<str>::from(","));
if (t_0) != 0 {
t_1 = Big::S(0i64);
t_2 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_3 = Big::S(1i64);
t_4 = __nm_bsub(t_2, t_3);
t_5 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_1.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_1.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop1", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_6 = (((__nm_btos(t_1.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop1", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_7 = __nm_sslice(&*(a0), ((__nm_btos(t_1)) as u64), ((__nm_btos(t_4)) as u64));
tcp_a0 = t_7;
a0 = tcp_a0;
continue 'l_tail;
} else {
r_8 = a0;
}
return r_8;
}
}

pub fn k_strata_storage_api_conformance_spec_case_88b4484e(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: u64 = 0u64;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Arc<str> = Arc::<str>::from("");
let mut tcp_a0: Arc<str> = Arc::<str>::from("");
'l_tail: loop {
__nm_tick("strata.storage_api.conformance.spec_cases/loop2");
t_0 = k_std_str_starts_with_27c40306_u(a0.clone(), Arc::<str>::from("|"));
if (t_0) != 0 {
t_1 = Big::S(1i64);
t_2 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_3 = Big::S(1i64);
t_4 = __nm_bsub(t_2, t_3);
t_5 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_1.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_5.clone(), t_1.clone())) | (__nm_blt(__nm_bsub(t_5.clone(), t_1.clone()), t_4.clone())))))))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop2", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_6 = (((__nm_btos(t_1.clone())) as u64)).wrapping_add(((__nm_btos(t_4.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_1.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_6)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.conformance.spec_cases/loop2", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_7 = __nm_sslice(&*(a0), ((__nm_btos(t_1)) as u64), ((__nm_btos(t_4)) as u64));
tcp_a0 = t_7;
a0 = tcp_a0;
continue 'l_tail;
} else {
r_8 = a0;
}
return r_8;
}
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ReadRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>> { k_strata_storage_api_covering_read_asking__33d0a9c5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>>>) };
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_l_0(mut cp_28: Tstrata_types_State, mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>> {
return { let __c0 = cp_28; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>> { k_strata_storage_api_covering_read_asking__33d0a9c5_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>>) };
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_l_1(mut cp_26: Tstrata_types_State, mut cp_27: Tstrata_types_ReadRequest, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>> {
return { let __c0 = cp_26; let __c1 = cp_27; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_bb81b09c| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6> { k_strata_storage_api_covering_read_asking__33d0a9c5_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_bb81b09c) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>>) };
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_l_2(mut cp_23: Tstrata_types_State, mut cp_24: Tstrata_types_ReadRequest, mut cp_25: Tstrata_types_Context, mut a0: Tstd_Option_bb81b09c) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6> {
return { let __c0 = cp_23; let __c1 = cp_24; let __c2 = cp_25; let __c3 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_StateNeed>>| -> Tstd_Tuple2_4db8d1a6 { k_strata_storage_api_covering_read_asking__33d0a9c5_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6>) };
}

pub fn k_strata_storage_api_covering_read_asking__33d0a9c5_l_3(mut cp_4: Tstrata_types_State, mut cp_5: Tstrata_types_ReadRequest, mut cp_6: Tstrata_types_Context, mut cp_7: Tstd_Option_bb81b09c, mut a0: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstd_Tuple2_4db8d1a6 {
let mut x_8: Tstrata_types_Result_65680078 = Tstrata_types_Result_65680078::__nm_zero();
let mut v_9: Tstrata_types_ReadResult = Tstrata_types_ReadResult::__nm_zero();
let mut v_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_13: u8 = 0u8;
let mut t_14: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_16: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut v_17: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_18: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_19: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_21: Tstd_Tuple2_4db8d1a6 = Tstd_Tuple2_4db8d1a6::__nm_zero();
let mut r_22: Tstd_Tuple2_4db8d1a6 = Tstd_Tuple2_4db8d1a6::__nm_zero();
x_8 = k_strata_kernel_read_read_with_stats_08389071_u(cp_4.clone(), cp_5.clone(), cp_6.clone(), cp_7.clone());
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_65680078::C0(__f0) => {
v_9 = __f0.clone();
r_22 = Tstd_Tuple2_4db8d1a6 { f_0: x_8, f_1: a0 };
}
__nm_Tstrata_types_Result_65680078::C1(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_0.clone();
t_12 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_13 = k_strata_types_ErrorKind_eq_2f326402_u(t_11, t_12);
if (t_13) != 0 {
t_14 = k_strata_kernel_query_plan_read_missing_wi_0147f859_u(cp_4, cp_5, cp_6, cp_7);
t_15 = k_std_array_concat_9cd32787_u(a0, t_14);
t_16 = v_10.f_3.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
r_19 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_17 = __f0.clone();
t_18 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
r_19 = { let mut __t = t_18; let __v = v_17; __nm_push("strata.storage_api.covering.read_asking_with_stats", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_20 = k_std_array_concat_9cd32787_u(t_15, r_19);
r_21 = Tstd_Tuple2_4db8d1a6 { f_0: x_8, f_1: t_20 };
} else {
r_21 = Tstd_Tuple2_4db8d1a6 { f_0: x_8, f_1: a0 };
}
r_22 = r_21;
}
_ => {
__nm_trap();
}
}
}
return r_22;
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

pub fn k_strata_storage_api_field_matches_ee2a27ac_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId, mut a2: Tstrata_types_Value) -> u8 {
let mut x_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: u8 = 0u8;
let mut v_2: i64 = 0i64;
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut v_6: i64 = 0i64;
let mut v_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_8: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_Value) -> u8> = (Arc::new(|_p0: Tstrata_types_Value| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>);
let mut r_12: u8 = 0u8;
x_0 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, a1);
{ let __nm_s = x_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_12 = k_strata_types_Value_eq_f48447d0_u(x_0, a2);
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1 = __f0.clone();
r_12 = k_strata_types_Value_eq_f48447d0_u(x_0, a2);
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0.clone();
r_12 = k_strata_types_Value_eq_f48447d0_u(x_0, a2);
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_3 = __f0.clone();
t_4 = k_strata_storage_api_sealed_is_blind_d25cc678(a2.clone());
if (t_4) != 0 {
r_5 = k_strata_storage_api_sealed_blind_matches_c0f4458f_u(v_3, a2);
} else {
r_5 = k_strata_types_Value_eq_f48447d0_u(x_0, a2);
}
r_12 = r_5;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_6 = __f0.clone();
r_12 = k_strata_types_Value_eq_f48447d0_u(x_0, a2);
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_7 = __f0.clone();
r_12 = k_strata_types_Value_eq_f48447d0_u(x_0, a2);
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_8 = __f0.clone();
t_11 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_Value| -> u8 { k_strata_storage_api_field_matches_ee2a27ac_u_l_9(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> u8>) };
r_12 = k_std_array_any_8ead2542_u(t_11, v_8);
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_storage_api_field_matches_ee2a27ac_u_l_9(mut cp_10: Tstrata_types_Value, mut a0: Tstrata_types_Value) -> u8 {
return k_strata_types_Value_eq_f48447d0_u(a0, cp_10);
}

pub fn k_strata_storage_api_generation_Generation_176b75ab(mut a0: Arc<str>) -> Tstd_Option_73fb89cd {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut x_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut r_39: Big = Big::default();
let mut r_40: Big = Big::default();
let mut r_41: Big = Big::default();
let mut x_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: u8 = 0u8;
let mut t_45: Big = Big::default();
let mut t_46: u8 = 0u8;
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut r_50: Big = Big::default();
let mut r_51: Big = Big::default();
let mut r_52: Big = Big::default();
let mut x_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: u8 = 0u8;
let mut t_56: u128 = 0u128;
let mut r_57: Tstd_Option_73fb89cd = Tstd_Option_73fb89cd::__nm_zero();
let mut r_58: Tstd_Option_73fb89cd = Tstd_Option_73fb89cd::__nm_zero();
t_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_1 = Big::S(32i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = Big::S(0i64);
t_4 = Big::S(32i64);
t_5 = k_std_array_range_b5e8a0dd_u(t_3, t_4);
t_6 = Big::S(0i64);
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.storage_api.generation.Generation.parse_nonce");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_8.clone())))) != 0 {
__nm_fail("strata.storage_api.generation.Generation.parse_nonce", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_13 = __nm_sbat(&*(a0.clone()), ((__nm_btos(t_8.clone())) as u64));
x_14 = __nm_bofu(((t_13) as u128));
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_8, t_15);
t_17 = Big::S(43i64);
t_18 = __nm_beq(x_14.clone(), t_17);
x_19 = ((t_16) & (t_18));
t_20 = Big::S(48i64);
t_21 = __nm_ble(t_20, x_14.clone());
t_22 = Big::S(57i64);
t_23 = __nm_ble(x_14.clone(), t_22);
t_24 = ((t_21) & (t_23));
if (t_24) != 0 {
t_25 = Big::S(48i64);
r_41 = __nm_bsub(x_14, t_25);
} else {
t_26 = Big::S(65i64);
t_27 = __nm_ble(t_26, x_14.clone());
t_28 = Big::S(70i64);
t_29 = __nm_ble(x_14.clone(), t_28);
t_30 = ((t_27) & (t_29));
if (t_30) != 0 {
t_31 = Big::S(55i64);
r_40 = __nm_bsub(x_14, t_31);
} else {
t_32 = Big::S(97i64);
t_33 = __nm_ble(t_32, x_14.clone());
t_34 = Big::S(102i64);
t_35 = __nm_ble(x_14.clone(), t_34);
t_36 = ((t_33) & (t_35));
if (t_36) != 0 {
t_37 = Big::S(87i64);
r_39 = __nm_bsub(x_14, t_37);
} else {
t_38 = Big::S(1i64);
r_39 = __nm_bneg(t_38);
}
r_40 = r_39;
}
r_41 = r_40;
}
x_42 = r_41;
if (x_19) != 0 {
r_52 = t_7;
} else {
t_43 = Big::S(0i64);
t_44 = __nm_blt(t_7.clone(), t_43);
if (t_44) != 0 {
r_51 = t_7;
} else {
t_45 = Big::S(0i64);
t_46 = __nm_blt(x_42.clone(), t_45);
if (t_46) != 0 {
t_47 = Big::S(1i64);
r_50 = __nm_bneg(t_47);
} else {
t_48 = Big::S(16i64);
t_49 = __nm_bmul(t_7, t_48);
r_50 = __nm_badd(t_49, x_42);
}
r_51 = r_50;
}
r_52 = r_51;
}
t_7 = r_52;
t_9 = (t_9).wrapping_add(1u64);
}
x_53 = t_7;
t_54 = Big::S(0i64);
t_55 = __nm_blt(x_53.clone(), t_54);
if (t_55) != 0 {
r_57 = Tstd_Option_73fb89cd { v: Arc::new(__nm_Tstd_Option_73fb89cd::C0) };
} else {
if (((__nm_blt(x_53.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("340282366920938463463374607431768211455"), x_53.clone())))) != 0 {
__nm_fail("strata.storage_api.generation.Generation.parse_nonce", &*(Arc::<str>::from("u128 out of range")));
} else {
}
t_56 = ((__nm_btos(x_53)) as u128);
r_57 = Tstd_Option_73fb89cd { v: Arc::new(__nm_Tstd_Option_73fb89cd::C1(t_56)) };
}
r_58 = r_57;
} else {
r_58 = Tstd_Option_73fb89cd { v: Arc::new(__nm_Tstd_Option_73fb89cd::C0) };
}
return r_58;
}

pub fn k_strata_storage_api_generation_Generation_2e351ec7(mut a0: Tstrata_storage_api_generation_Generation) -> Arc<dyn Fn(u128) -> Tstrata_storage_api_generation_Generation> {
return { let __c0 = a0; (Arc::new(move |_a0: u128| -> Tstrata_storage_api_generation_Generation { k_strata_storage_api_generation_Generation_2e351ec7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u128) -> Tstrata_storage_api_generation_Generation>) };
}

pub fn k_strata_storage_api_generation_Generation_2e351ec7_l_0(mut cp_1: Tstrata_storage_api_generation_Generation, mut a0: u128) -> Tstrata_storage_api_generation_Generation {
return Tstrata_storage_api_generation_Generation { f_0: a0, ..cp_1 };
}

pub fn k_strata_storage_api_generation_Generation_2e351ec7_u(mut a0: Tstrata_storage_api_generation_Generation, mut a1: u128) -> Tstrata_storage_api_generation_Generation {
return Tstrata_storage_api_generation_Generation { f_0: a1, ..a0 };
}

pub fn k_strata_storage_api_generation_Generation_4dc71da0(mut a0: Tstrata_storage_api_generation_Generation) -> Tstrata_storage_api_generation_Generation {
let mut t_0: u64 = 0u64;
let mut t_1: u64 = 0u64;
t_0 = a0.f_1.clone();
t_1 = (t_0).wrapping_add(1u64);
if ((((t_1) < (t_0)) as u8)) != 0 {
__nm_fail("strata.storage_api.generation.Generation.raised", &*(Arc::<str>::from("u64 overflow")));
} else {
}
return Tstrata_storage_api_generation_Generation { f_1: t_1, ..a0 };
}

pub fn k_strata_storage_api_generation_Generation_97b7051e(mut a0: u128) -> Tstrata_storage_api_generation_Generation {
return Tstrata_storage_api_generation_Generation { f_0: a0, f_1: 1u64 };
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

pub fn k_strata_storage_api_idempotency_retention_3b3613fe(mut a0: Tstrata_types_Intent) -> Arc<dyn Fn(Tstrata_types_Context) -> i64> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> i64 { k_strata_storage_api_idempotency_retention_3b3613fe_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> i64>) };
}

pub fn k_strata_storage_api_idempotency_retention_3b3613fe_l_0(mut cp_1: Tstrata_types_Intent, mut a0: Tstrata_types_Context) -> i64 {
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_5: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_6: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_28: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_29: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_34: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_35: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_38: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_39: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_40: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_41: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_44: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_45: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_46: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_47: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_48: u64 = 0u64;
let mut v_49: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_50: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut v_52: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_53: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_54: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_55: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_60: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_61: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_62: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_63: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_64: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_65: u64 = 0u64;
let mut v_66: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_67: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_68: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_70: u8 = 0u8;
let mut t_71: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: u8 = 0u8;
let mut r_76: i64 = 0i64;
let mut r_77: i64 = 0i64;
let mut r_78: i64 = 0i64;
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
v_12 = __f3.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_28 = __f0.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_29 = __f0.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
v_42 = __f3.clone();
v_43 = __f4.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
v_48 = __f4.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
r_70 = 1u8;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_52 = __f0.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_53 = __f0.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
v_62 = __f2.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
v_65 = __f2.clone();
v_66 = __f3.clone();
r_70 = 0u8;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
v_69 = __f2.clone();
r_70 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_70) != 0 {
r_78 = k_strata_storage_api_OPERATION_RETENTION_M_3bbca393(0u8);
} else {
t_71 = a0.f_1.clone();
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_77 = k_strata_storage_api_IDEMPOTENCY_RETENTION_b7e2d85d(0u8);
}
__nm_Tstrata_types_Principal::C1 => {
r_77 = k_strata_storage_api_IDEMPOTENCY_RETENTION_b7e2d85d(0u8);
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_72 = __f0.clone();
t_73 = v_72.f_0.clone();
t_74 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_75 = k_std_str_starts_with_27c40306_u(t_73, t_74);
if (t_75) != 0 {
r_76 = k_strata_storage_api_AUTOMATION_STEP_RETEN_37c0603f(0u8);
} else {
r_76 = k_strata_storage_api_IDEMPOTENCY_RETENTION_b7e2d85d(0u8);
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_78 = r_77;
}
return r_78;
}

pub fn k_strata_storage_api_idempotency_retention_3b3613fe_u(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> i64 {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_2: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_3: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_4: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut v_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_26: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_29: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_32: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_33: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_37: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_38: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_39: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_40: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_41: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_42: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_43: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_44: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_45: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_46: u64 = 0u64;
let mut v_47: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_48: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_51: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_52: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_53: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_55: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_56: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_57: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_58: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_59: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_60: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_61: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_62: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_63: u64 = 0u64;
let mut v_64: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_65: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_66: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_67: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_68: u8 = 0u8;
let mut t_69: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_70: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: u8 = 0u8;
let mut r_74: i64 = 0i64;
let mut r_75: i64 = 0i64;
let mut r_76: i64 = 0i64;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
v_4 = __f2.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
v_9 = __f2.clone();
v_10 = __f3.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
v_25 = __f2.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_26 = __f0.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_27 = __f0.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_28 = __f0.clone();
v_29 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
v_32 = __f2.clone();
v_33 = __f3.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_37 = __f0.clone();
v_38 = __f1.clone();
v_39 = __f2.clone();
v_40 = __f3.clone();
v_41 = __f4.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
v_45 = __f3.clone();
v_46 = __f4.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_68 = 1u8;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_50 = __f0.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_51 = __f0.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_52 = __f0.clone();
v_53 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_54 = __f0.clone();
v_55 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
v_60 = __f2.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
v_64 = __f3.clone();
r_68 = 0u8;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
r_68 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_68) != 0 {
r_76 = k_strata_storage_api_OPERATION_RETENTION_M_3bbca393(0u8);
} else {
t_69 = a1.f_1.clone();
{ let __nm_s = t_69;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_75 = k_strata_storage_api_IDEMPOTENCY_RETENTION_b7e2d85d(0u8);
}
__nm_Tstrata_types_Principal::C1 => {
r_75 = k_strata_storage_api_IDEMPOTENCY_RETENTION_b7e2d85d(0u8);
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_70 = __f0.clone();
t_71 = v_70.f_0.clone();
t_72 = k_strata_kernel_automation_AUTOMATION_PREF_5af374f8(0u8);
t_73 = k_std_str_starts_with_27c40306_u(t_71, t_72);
if (t_73) != 0 {
r_74 = k_strata_storage_api_AUTOMATION_STEP_RETEN_37c0603f(0u8);
} else {
r_74 = k_strata_storage_api_IDEMPOTENCY_RETENTION_b7e2d85d(0u8);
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
return r_76;
}

pub fn k_strata_storage_api_idempotency_scope_234837e8(mut a0: Tstrata_types_Principal) -> Arc<str> {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = k_strata_kernel_json_types_Principal_caa8aa5f(a0);
return k_strata_kernel_canon_canonical_json_57023ca2(t_0);
}

pub fn k_strata_storage_api_idempotency_scope_for_45c69413(mut a0: Tstrata_types_Intent) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<str> { k_strata_storage_api_idempotency_scope_for_45c69413_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<str>>) };
}

pub fn k_strata_storage_api_idempotency_scope_for_45c69413_l_0(mut cp_3: Tstrata_types_Intent, mut a0: Tstrata_types_Context) -> Arc<str> {
let mut t_1: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_2: Arc<str> = Arc::<str>::from("");
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_7: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_8: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_23: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_30: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_31: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_37: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_39: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_40: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_41: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_42: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_43: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_44: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_45: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_46: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_47: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_48: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_49: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_50: u64 = 0u64;
let mut v_51: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_52: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut v_56: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_57: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_58: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_59: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_62: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_63: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_64: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_65: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_66: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_67: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_68: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_69: u64 = 0u64;
let mut v_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_71: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_72: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_74: Arc<str> = Arc::<str>::from("");
t_1 = a0.f_1.clone();
x_2 = k_strata_storage_api_idempotency_scope_234837e8(t_1);
{ let __nm_s = cp_3;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
v_29 = __f2.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_30 = __f0.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_31 = __f0.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
v_37 = __f3.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_38 = __f0.clone();
v_39 = __f1.clone();
v_40 = __f2.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_41 = __f0.clone();
v_42 = __f1.clone();
v_43 = __f2.clone();
v_44 = __f3.clone();
v_45 = __f4.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_46 = __f0.clone();
v_47 = __f1.clone();
v_48 = __f2.clone();
v_49 = __f3.clone();
v_50 = __f4.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
v_53 = __f2.clone();
t_54 = __nm_cat(&*(x_2), &*(Arc::<str>::from("|op:")));
t_55 = v_51.f_0.clone();
r_74 = __nm_cat(&*(t_54), &*(t_55));
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_56 = __f0.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_57 = __f0.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
v_66 = __f2.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_67 = __f0.clone();
v_68 = __f1.clone();
v_69 = __f2.clone();
v_70 = __f3.clone();
r_74 = x_2;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_71 = __f0.clone();
v_72 = __f1.clone();
v_73 = __f2.clone();
r_74 = x_2;
}
_ => {
__nm_trap();
}
}
}
return r_74;
}

pub fn k_strata_storage_api_idempotency_scope_for_45c69413_u(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> Arc<str> {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_5: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_6: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_8: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_15: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_23: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut v_27: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_28: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_29: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_31: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_34: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_35: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_37: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_38: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_39: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_40: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_41: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_42: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_43: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_44: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_45: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_46: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_47: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_48: u64 = 0u64;
let mut v_49: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_50: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut v_54: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_55: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_56: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_57: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_59: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_60: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_61: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_62: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_63: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_64: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_65: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_66: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_67: u64 = 0u64;
let mut v_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_69: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_70: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_72: Arc<str> = Arc::<str>::from("");
t_0 = a1.f_1.clone();
x_1 = k_strata_storage_api_idempotency_scope_234837e8(t_0);
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_2 = __f0.clone();
v_3 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
v_6 = __f2.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_7 = __f0.clone();
v_8 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
v_12 = __f3.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_28 = __f0.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_29 = __f0.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_30 = __f0.clone();
v_31 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
v_34 = __f2.clone();
v_35 = __f3.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_36 = __f0.clone();
v_37 = __f1.clone();
v_38 = __f2.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
v_41 = __f2.clone();
v_42 = __f3.clone();
v_43 = __f4.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
v_47 = __f3.clone();
v_48 = __f4.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_49 = __f0.clone();
v_50 = __f1.clone();
v_51 = __f2.clone();
t_52 = __nm_cat(&*(x_1), &*(Arc::<str>::from("|op:")));
t_53 = v_49.f_0.clone();
r_72 = __nm_cat(&*(t_52), &*(t_53));
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_54 = __f0.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_55 = __f0.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_56 = __f0.clone();
v_57 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_58 = __f0.clone();
v_59 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_60 = __f0.clone();
v_61 = __f1.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_62 = __f0.clone();
v_63 = __f1.clone();
v_64 = __f2.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_65 = __f0.clone();
v_66 = __f1.clone();
v_67 = __f2.clone();
v_68 = __f3.clone();
r_72 = x_1;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
v_71 = __f2.clone();
r_72 = x_1;
}
_ => {
__nm_trap();
}
}
}
return r_72;
}

pub fn k_strata_storage_api_jobs_DEFAULT_ATTEMPTS_fa20463a(mut a0: u8) -> u32 {
return 5u32;
}

pub fn k_strata_storage_api_jobs_DEFAULT_FIRST_DE_0ccc3a52(mut a0: u8) -> i64 {
return (10000u64 as i64);
}

pub fn k_strata_storage_api_jobs_DEFAULT_LEASE_MS_67067085(mut a0: u8) -> i64 {
return (60000u64 as i64);
}

pub fn k_strata_storage_api_jobs_DEFAULT_MAX_DELA_91cbd6a3(mut a0: u8) -> i64 {
return (3600000u64 as i64);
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

pub fn k_strata_storage_api_jobs_ExceptionKind_eq_1020b315_u(mut a0: Tstrata_storage_api_jobs_ExceptionKind, mut a1: Tstrata_storage_api_jobs_ExceptionKind) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_ExceptionKind::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C3 => {
r_0 = Big::S(3i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_ExceptionKind::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C3 => {
r_2 = Big::S(3i64);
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
__nm_Tstrata_storage_api_jobs_ExceptionKind::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C2 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C3 => {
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

pub fn k_strata_storage_api_jobs_ExceptionKind_se_95efbb07(mut a0: Tstrata_storage_api_jobs_ExceptionKind) -> u8 {
let mut r_0: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_ExceptionKind::C0 => {
r_0 = 0u8;
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C1 => {
r_0 = 0u8;
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C2 => {
r_0 = 1u8;
}
__nm_Tstrata_storage_api_jobs_ExceptionKind::C3 => {
r_0 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_0;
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

pub fn k_strata_storage_api_jobs_JobState_ended_2eb71388(mut a0: Tstrata_storage_api_jobs_JobState) -> u8 {
let mut r_0: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_JobState::C0 => {
r_0 = 0u8;
}
__nm_Tstrata_storage_api_jobs_JobState::C1 => {
r_0 = 0u8;
}
__nm_Tstrata_storage_api_jobs_JobState::C2 => {
r_0 = 1u8;
}
__nm_Tstrata_storage_api_jobs_JobState::C3 => {
r_0 = 1u8;
}
__nm_Tstrata_storage_api_jobs_JobState::C4 => {
r_0 = 1u8;
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_storage_api_jobs_JobState_eq_af85877f_u(mut a0: Tstrata_storage_api_jobs_JobState, mut a1: Tstrata_storage_api_jobs_JobState) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_JobState::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_storage_api_jobs_JobState::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_storage_api_jobs_JobState::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_storage_api_jobs_JobState::C3 => {
r_0 = Big::S(3i64);
}
__nm_Tstrata_storage_api_jobs_JobState::C4 => {
r_0 = Big::S(4i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_JobState::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_storage_api_jobs_JobState::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_storage_api_jobs_JobState::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_storage_api_jobs_JobState::C3 => {
r_2 = Big::S(3i64);
}
__nm_Tstrata_storage_api_jobs_JobState::C4 => {
r_2 = Big::S(4i64);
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
__nm_Tstrata_storage_api_jobs_JobState::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_JobState::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_JobState::C2 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_JobState::C3 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_JobState::C4 => {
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

pub fn k_strata_storage_api_jobs_MAX_JOB_KEY_LEN_b0bd9b12(mut a0: u8) -> Big {
return Big::S(255i64);
}

pub fn k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(mut a0: u8) -> Tstrata_storage_api_jobs_RetryPolicy {
let mut t_0: u32 = 0u32;
let mut t_1: i64 = 0i64;
let mut t_2: i64 = 0i64;
let mut t_3: i64 = 0i64;
t_0 = k_strata_storage_api_jobs_DEFAULT_ATTEMPTS_fa20463a(0u8);
t_1 = k_strata_storage_api_jobs_DEFAULT_FIRST_DE_0ccc3a52(0u8);
t_2 = k_strata_storage_api_jobs_DEFAULT_MAX_DELA_91cbd6a3(0u8);
t_3 = k_strata_storage_api_jobs_DEFAULT_LEASE_MS_67067085(0u8);
return Tstrata_storage_api_jobs_RetryPolicy { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3 };
}

pub fn k_strata_storage_api_jobs_RunState_ended_11cdc029(mut a0: Tstrata_storage_api_jobs_RunState) -> u8 {
let mut r_0: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_RunState::C0 => {
r_0 = 0u8;
}
__nm_Tstrata_storage_api_jobs_RunState::C1 => {
r_0 = 0u8;
}
__nm_Tstrata_storage_api_jobs_RunState::C2 => {
r_0 = 0u8;
}
__nm_Tstrata_storage_api_jobs_RunState::C3 => {
r_0 = 0u8;
}
__nm_Tstrata_storage_api_jobs_RunState::C4 => {
r_0 = 1u8;
}
__nm_Tstrata_storage_api_jobs_RunState::C5 => {
r_0 = 1u8;
}
__nm_Tstrata_storage_api_jobs_RunState::C6 => {
r_0 = 1u8;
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

pub fn k_strata_storage_api_jobs_StepState_eq_48309e53_u(mut a0: Tstrata_storage_api_jobs_StepState, mut a1: Tstrata_storage_api_jobs_StepState) -> u8 {
let mut r_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut r_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut r_5: u8 = 0u8;
let mut r_6: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_StepState::C0 => {
r_0 = Big::S(0i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C1 => {
r_0 = Big::S(1i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C2 => {
r_0 = Big::S(2i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C3 => {
r_0 = Big::S(3i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C4 => {
r_0 = Big::S(4i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C5 => {
r_0 = Big::S(5i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C6 => {
r_0 = Big::S(6i64);
}
_ => {
__nm_trap();
}
}
}
x_1 = r_0;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_StepState::C0 => {
r_2 = Big::S(0i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C1 => {
r_2 = Big::S(1i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C2 => {
r_2 = Big::S(2i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C3 => {
r_2 = Big::S(3i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C4 => {
r_2 = Big::S(4i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C5 => {
r_2 = Big::S(5i64);
}
__nm_Tstrata_storage_api_jobs_StepState::C6 => {
r_2 = Big::S(6i64);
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
__nm_Tstrata_storage_api_jobs_StepState::C0 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_StepState::C1 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_StepState::C2 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_StepState::C3 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_StepState::C4 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_StepState::C5 => {
r_5 = 1u8;
}
__nm_Tstrata_storage_api_jobs_StepState::C6 => {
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

pub fn k_strata_storage_api_jobs_apply_cancel_54c2c6b7(mut a0: Tstrata_storage_api_jobs_Job) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange> { k_strata_storage_api_jobs_apply_cancel_54c2c6b7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange>>) };
}

pub fn k_strata_storage_api_jobs_apply_cancel_54c2c6b7_l_0(mut cp_23: Tstrata_storage_api_jobs_Job, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange> {
return { let __c0 = cp_23; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_storage_api_jobs_JobChange { k_strata_storage_api_jobs_apply_cancel_54c2c6b7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange>) };
}

pub fn k_strata_storage_api_jobs_apply_cancel_54c2c6b7_l_1(mut cp_2: Tstrata_storage_api_jobs_Job, mut cp_17: Arc<str>, mut a0: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange {
let mut t_3: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_8: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_10: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_11: u32 = 0u32;
let mut t_12: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut r_22: Tstrata_storage_api_jobs_JobChange = Tstrata_storage_api_jobs_JobChange::__nm_zero();
t_3 = cp_2.f_3.clone();
t_4 = k_strata_storage_api_jobs_JobState_ended_2eb71388(t_3);
if (t_4) != 0 {
r_22 = Tstrata_storage_api_jobs_JobChange { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobChange::C1(cp_2)) };
} else {
t_5 = cp_2.f_0.clone();
t_6 = cp_2.f_1.clone();
t_7 = cp_2.f_2.clone();
t_8 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C4) };
t_9 = cp_2.f_4.clone();
t_10 = cp_2.f_5.clone();
t_11 = cp_2.f_6.clone();
t_12 = cp_2.f_7.clone();
t_13 = cp_2.f_8.clone();
t_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_15 = cp_2.f_10.clone();
t_16 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a0)) };
t_18 = k_strata_storage_api_jobs_clip_error_c00d0455(cp_17);
t_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_18)) };
t_20 = cp_2.f_13.clone();
t_21 = Tstrata_storage_api_jobs_Job { f_0: t_5, f_1: t_6, f_2: t_7, f_3: t_8, f_4: t_9, f_5: t_10, f_6: t_11, f_7: t_12, f_8: t_13, f_9: t_14, f_10: t_15, f_11: t_16, f_12: t_19, f_13: t_20 };
r_22 = Tstrata_storage_api_jobs_JobChange { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobChange::C2(t_21)) };
}
return r_22;
}

pub fn k_strata_storage_api_jobs_apply_cancel_54c2c6b7_u(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Arc<str>, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_5: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_8: u32 = 0u32;
let mut t_9: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut r_18: Tstrata_storage_api_jobs_JobChange = Tstrata_storage_api_jobs_JobChange::__nm_zero();
t_0 = a0.f_3.clone();
t_1 = k_strata_storage_api_jobs_JobState_ended_2eb71388(t_0);
if (t_1) != 0 {
r_18 = Tstrata_storage_api_jobs_JobChange { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobChange::C1(a0)) };
} else {
t_2 = a0.f_0.clone();
t_3 = a0.f_1.clone();
t_4 = a0.f_2.clone();
t_5 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C4) };
t_6 = a0.f_4.clone();
t_7 = a0.f_5.clone();
t_8 = a0.f_6.clone();
t_9 = a0.f_7.clone();
t_10 = a0.f_8.clone();
t_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_12 = a0.f_10.clone();
t_13 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a2)) };
t_14 = k_strata_storage_api_jobs_clip_error_c00d0455(a1);
t_15 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_14)) };
t_16 = a0.f_13.clone();
t_17 = Tstrata_storage_api_jobs_Job { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: t_11, f_10: t_12, f_11: t_13, f_12: t_15, f_13: t_16 };
r_18 = Tstrata_storage_api_jobs_JobChange { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobChange::C2(t_17)) };
}
return r_18;
}

pub fn k_strata_storage_api_jobs_apply_lease_12ea6629(mut a0: Tstrata_storage_api_jobs_Job) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Lease>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Lease> { k_strata_storage_api_jobs_apply_lease_12ea6629_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Lease>>) };
}

pub fn k_strata_storage_api_jobs_apply_lease_12ea6629_l_0(mut cp_58: Tstrata_storage_api_jobs_Job, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Lease> {
return { let __c0 = cp_58; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_storage_api_jobs_Lease { k_strata_storage_api_jobs_apply_lease_12ea6629_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Lease>) };
}

pub fn k_strata_storage_api_jobs_apply_lease_12ea6629_l_1(mut cp_2: Tstrata_storage_api_jobs_Job, mut cp_52: Arc<str>, mut a0: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Lease {
let mut t_3: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_4: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut x_5: u8 = 0u8;
let mut t_6: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_7: u32 = 0u32;
let mut t_8: u32 = 0u32;
let mut t_9: u8 = 0u8;
let mut x_10: u8 = 0u8;
let mut t_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_12: u32 = 0u32;
let mut t_13: Big = Big::default();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut r_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: u32 = 0u32;
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut r_25: u32 = 0u32;
let mut x_26: u32 = 0u32;
let mut t_27: u64 = 0u64;
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut x_33: u64 = 0u64;
let mut t_34: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_35: i64 = 0i64;
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut x_38: Big = Big::default();
let mut t_39: i64 = 0i64;
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: i64 = 0i64;
let mut x_45: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_49: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_50: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_51: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_54: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: u64 = 0u64;
let mut x_57: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
t_3 = cp_2.f_3.clone();
t_4 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
x_5 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_3, t_4);
t_6 = cp_2.f_7.clone();
t_7 = t_6.f_0.clone();
t_8 = cp_2.f_6.clone();
t_9 = (((t_7) <= (t_8)) as u8);
x_10 = ((x_5) & (t_9));
if (x_5) != 0 {
t_11 = cp_2.f_10.clone();
t_12 = cp_2.f_6.clone();
t_13 = __nm_bofu(((t_12) as u128));
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(&*(Arc::<str>::from("attempt ")), &*(t_14));
t_16 = __nm_cat(&*(t_15), &*(Arc::<str>::from(": the lease expired before a result was reported")));
r_17 = { let mut __t = t_11; let __v = t_16; __nm_push("strata.storage_api.jobs.apply_lease", &mut __t, __v); __t };
} else {
r_17 = cp_2.f_10.clone();
}
x_18 = r_17;
if (x_10) != 0 {
r_25 = cp_2.f_6.clone();
} else {
t_19 = cp_2.f_6.clone();
t_20 = __nm_bofu(((t_19) as u128));
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
t_23 = Big::S(4294967295i64);
t_24 = k_std_int_min_dc475d91_u(t_22, t_23);
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_24.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_lease", &*(Arc::<str>::from("u32 out of range")));
} else {
}
r_25 = ((__nm_btos(t_24)) as u32);
}
x_26 = r_25;
t_27 = cp_2.f_8.clone();
t_28 = __nm_bofu(((t_27) as u128));
t_29 = Big::S(1i64);
t_30 = __nm_badd(t_28, t_29);
t_31 = __nm_blit("18446744073709551615");
t_32 = k_std_int_min_dc475d91_u(t_30, t_31);
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_32.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_lease", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_33 = ((__nm_btos(t_32)) as u64);
t_34 = cp_2.f_7.clone();
t_35 = t_34.f_3.clone();
t_36 = __nm_bofs(((t_35) as i128));
t_37 = Big::S(1i64);
x_38 = k_std_int_max_e3d80f03_u(t_36, t_37);
t_39 = a0.f_0.clone();
t_40 = __nm_bofs(((t_39) as i128));
t_41 = __nm_badd(t_40, x_38);
t_42 = Big::S(9223372036854775807i64);
t_43 = k_std_int_min_dc475d91_u(t_41, t_42);
if (((__nm_blt(t_43.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_43.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_lease", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_44 = ((__nm_btos(t_43)) as i64);
x_45 = Tstrata_types_Timestamp { f_0: t_44 };
t_46 = cp_2.f_0.clone();
t_47 = cp_2.f_1.clone();
t_48 = cp_2.f_2.clone();
t_49 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
t_50 = cp_2.f_5.clone();
t_51 = cp_2.f_7.clone();
t_53 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(cp_52)) };
t_54 = cp_2.f_11.clone();
t_55 = cp_2.f_12.clone();
t_56 = cp_2.f_13.clone();
x_57 = Tstrata_storage_api_jobs_Job { f_0: t_46, f_1: t_47, f_2: t_48, f_3: t_49, f_4: x_45.clone(), f_5: t_50, f_6: x_26, f_7: t_51, f_8: x_33, f_9: t_53, f_10: x_18, f_11: t_54, f_12: t_55, f_13: t_56 };
return Tstrata_storage_api_jobs_Lease { f_0: x_57, f_1: x_33, f_2: x_45, f_3: x_10 };
}

pub fn k_strata_storage_api_jobs_apply_lease_12ea6629_u(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Arc<str>, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Lease {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_1: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut x_2: u8 = 0u8;
let mut t_3: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_4: u32 = 0u32;
let mut t_5: u32 = 0u32;
let mut t_6: u8 = 0u8;
let mut x_7: u8 = 0u8;
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: u32 = 0u32;
let mut t_10: Big = Big::default();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: u32 = 0u32;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut r_22: u32 = 0u32;
let mut x_23: u32 = 0u32;
let mut t_24: u64 = 0u64;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut x_30: u64 = 0u64;
let mut t_31: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_32: i64 = 0i64;
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut x_35: Big = Big::default();
let mut t_36: i64 = 0i64;
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: i64 = 0i64;
let mut x_42: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_46: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_47: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_48: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_49: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_50: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_52: u64 = 0u64;
let mut x_53: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
t_0 = a0.f_3.clone();
t_1 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
x_2 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_0, t_1);
t_3 = a0.f_7.clone();
t_4 = t_3.f_0.clone();
t_5 = a0.f_6.clone();
t_6 = (((t_4) <= (t_5)) as u8);
x_7 = ((x_2) & (t_6));
if (x_2) != 0 {
t_8 = a0.f_10.clone();
t_9 = a0.f_6.clone();
t_10 = __nm_bofu(((t_9) as u128));
t_11 = __nm_bdec(t_10);
t_12 = __nm_cat(&*(Arc::<str>::from("attempt ")), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(": the lease expired before a result was reported")));
r_14 = { let mut __t = t_8; let __v = t_13; __nm_push("strata.storage_api.jobs.apply_lease", &mut __t, __v); __t };
} else {
r_14 = a0.f_10.clone();
}
x_15 = r_14;
if (x_7) != 0 {
r_22 = a0.f_6.clone();
} else {
t_16 = a0.f_6.clone();
t_17 = __nm_bofu(((t_16) as u128));
t_18 = Big::S(1i64);
t_19 = __nm_badd(t_17, t_18);
t_20 = Big::S(4294967295i64);
t_21 = k_std_int_min_dc475d91_u(t_19, t_20);
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_21.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_lease", &*(Arc::<str>::from("u32 out of range")));
} else {
}
r_22 = ((__nm_btos(t_21)) as u32);
}
x_23 = r_22;
t_24 = a0.f_8.clone();
t_25 = __nm_bofu(((t_24) as u128));
t_26 = Big::S(1i64);
t_27 = __nm_badd(t_25, t_26);
t_28 = __nm_blit("18446744073709551615");
t_29 = k_std_int_min_dc475d91_u(t_27, t_28);
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_29.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_lease", &*(Arc::<str>::from("u64 out of range")));
} else {
}
x_30 = ((__nm_btos(t_29)) as u64);
t_31 = a0.f_7.clone();
t_32 = t_31.f_3.clone();
t_33 = __nm_bofs(((t_32) as i128));
t_34 = Big::S(1i64);
x_35 = k_std_int_max_e3d80f03_u(t_33, t_34);
t_36 = a2.f_0.clone();
t_37 = __nm_bofs(((t_36) as i128));
t_38 = __nm_badd(t_37, x_35);
t_39 = Big::S(9223372036854775807i64);
t_40 = k_std_int_min_dc475d91_u(t_38, t_39);
if (((__nm_blt(t_40.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_40.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_lease", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_41 = ((__nm_btos(t_40)) as i64);
x_42 = Tstrata_types_Timestamp { f_0: t_41 };
t_43 = a0.f_0.clone();
t_44 = a0.f_1.clone();
t_45 = a0.f_2.clone();
t_46 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
t_47 = a0.f_5.clone();
t_48 = a0.f_7.clone();
t_49 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(a1)) };
t_50 = a0.f_11.clone();
t_51 = a0.f_12.clone();
t_52 = a0.f_13.clone();
x_53 = Tstrata_storage_api_jobs_Job { f_0: t_43, f_1: t_44, f_2: t_45, f_3: t_46, f_4: x_42.clone(), f_5: t_47, f_6: x_23, f_7: t_48, f_8: x_30, f_9: t_49, f_10: x_15, f_11: t_50, f_12: t_51, f_13: t_52 };
return Tstrata_storage_api_jobs_Lease { f_0: x_53, f_1: x_30, f_2: x_42, f_3: x_7 };
}

pub fn k_strata_storage_api_jobs_apply_report_2facb42d(mut a0: Tstrata_storage_api_jobs_Job) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_storage_api_jobs_JobReport) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_storage_api_jobs_JobReport) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb>> { k_strata_storage_api_jobs_apply_report_2facb42d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_storage_api_jobs_JobReport) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb>>>) };
}

pub fn k_strata_storage_api_jobs_apply_report_2facb42d_l_0(mut cp_162: Tstrata_storage_api_jobs_Job, mut a0: u64) -> Arc<dyn Fn(Tstrata_storage_api_jobs_JobReport) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb>> {
return { let __c0 = cp_162; let __c1 = a0; (Arc::new(move |_a0: Tstrata_storage_api_jobs_JobReport| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb> { k_strata_storage_api_jobs_apply_report_2facb42d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_jobs_JobReport) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb>>) };
}

pub fn k_strata_storage_api_jobs_apply_report_2facb42d_l_1(mut cp_160: Tstrata_storage_api_jobs_Job, mut cp_161: u64, mut a0: Tstrata_storage_api_jobs_JobReport) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb> {
return { let __c0 = cp_160; let __c1 = cp_161; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_3f5a2dfb { k_strata_storage_api_jobs_apply_report_2facb42d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb>) };
}

pub fn k_strata_storage_api_jobs_apply_report_2facb42d_l_2(mut cp_3: Tstrata_storage_api_jobs_Job, mut cp_15: u64, mut cp_45: Tstrata_storage_api_jobs_JobReport, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb {
let mut t_4: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_5: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_16: u64 = 0u64;
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: u64 = 0u64;
let mut t_24: Big = Big::default();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_29: i64 = 0i64;
let mut t_30: Big = Big::default();
let mut t_31: i64 = 0i64;
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_35: i64 = 0i64;
let mut t_36: Big = Big::default();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: i64 = 0i64;
let mut t_41: Big = Big::default();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_49: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_50: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_51: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_52: u32 = 0u32;
let mut t_53: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_54: u64 = 0u64;
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_57: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_59: u64 = 0u64;
let mut t_60: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut v_61: Arc<str> = Arc::<str>::from("");
let mut v_62: u8 = 0u8;
let mut t_63: u8 = 0u8;
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_67: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_68: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_69: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_70: u32 = 0u32;
let mut t_71: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_72: u64 = 0u64;
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_74: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_75: u32 = 0u32;
let mut t_76: Big = Big::default();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_83: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_84: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_85: u32 = 0u32;
let mut t_86: u32 = 0u32;
let mut t_87: u8 = 0u8;
let mut r_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_90: u64 = 0u64;
let mut t_91: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_95: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_96: i64 = 0i64;
let mut t_97: Big = Big::default();
let mut t_98: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_99: u32 = 0u32;
let mut t_100: i64 = 0i64;
let mut t_101: Big = Big::default();
let mut t_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut t_104: Big = Big::default();
let mut t_105: Big = Big::default();
let mut t_106: Big = Big::default();
let mut t_107: i64 = 0i64;
let mut t_108: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_109: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_110: u32 = 0u32;
let mut t_111: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_112: u64 = 0u64;
let mut t_113: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_115: u32 = 0u32;
let mut t_116: Big = Big::default();
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_123: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_124: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_125: u64 = 0u64;
let mut t_126: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut r_127: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
let mut v_128: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_129: Arc<str> = Arc::<str>::from("");
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_132: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_133: i64 = 0i64;
let mut t_134: Big = Big::default();
let mut t_135: i64 = 0i64;
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: i64 = 0i64;
let mut t_139: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_140: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_141: u32 = 0u32;
let mut t_142: Big = Big::default();
let mut t_143: Big = Big::default();
let mut t_144: Big = Big::default();
let mut t_145: Big = Big::default();
let mut t_146: Big = Big::default();
let mut t_147: u32 = 0u32;
let mut t_148: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_149: u64 = 0u64;
let mut t_150: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_151: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_152: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_153: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_154: u64 = 0u64;
let mut t_155: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut r_156: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
let mut r_157: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
let mut r_158: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
let mut r_159: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
t_4 = cp_3.f_3.clone();
t_5 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
t_6 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_4, t_5);
t_7 = ((t_6) ^ (1u8));
if (t_7) != 0 {
t_8 = cp_3.f_0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("job ")), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" is ")));
t_11 = cp_3.f_3.clone();
t_12 = k_strata_storage_api_jobs_JobState_as_str_9bd116a9(t_11);
t_13 = __nm_cat(&*(t_10), &*(t_12));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(", not leased: the report is refused")));
r_159 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C1(t_14)) };
} else {
t_16 = cp_3.f_8.clone();
t_17 = (((cp_15) == (t_16)) as u8);
t_18 = ((t_17) ^ (1u8));
if (t_18) != 0 {
t_19 = __nm_bofu(((cp_15) as u128));
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(&*(Arc::<str>::from("the lease token ")), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" is superseded by ")));
t_23 = cp_3.f_8.clone();
t_24 = __nm_bofu(((t_23) as u128));
t_25 = __nm_bdec(t_24);
t_26 = __nm_cat(&*(t_22), &*(t_25));
t_27 = __nm_cat(&*(t_26), &*(Arc::<str>::from(" (SCH-011)")));
r_158 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C1(t_27)) };
} else {
t_28 = cp_3.f_4.clone();
t_29 = t_28.f_0.clone();
t_30 = __nm_bofs(((t_29) as i128));
t_31 = a0.f_0.clone();
t_32 = __nm_bofs(((t_31) as i128));
t_33 = __nm_blt(t_30, t_32);
if (t_33) != 0 {
t_34 = cp_3.f_4.clone();
t_35 = t_34.f_0.clone();
t_36 = __nm_bofs(((t_35) as i128));
t_37 = __nm_bdec(t_36);
t_38 = __nm_cat(&*(Arc::<str>::from("the lease expired at ")), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(" before the result was reported at ")));
t_40 = a0.f_0.clone();
t_41 = __nm_bofs(((t_40) as i128));
t_42 = __nm_bdec(t_41);
t_43 = __nm_cat(&*(t_39), &*(t_42));
t_44 = __nm_cat(&*(t_43), &*(Arc::<str>::from(" (SCH-1526)")));
r_157 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C1(t_44)) };
} else {
{ let __nm_s = cp_45.clone();
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_JobReport::C0 => {
t_46 = cp_3.f_0.clone();
t_47 = cp_3.f_1.clone();
t_48 = cp_3.f_2.clone();
t_49 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C2) };
t_50 = cp_3.f_4.clone();
t_51 = cp_3.f_5.clone();
t_52 = cp_3.f_6.clone();
t_53 = cp_3.f_7.clone();
t_54 = cp_3.f_8.clone();
t_55 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_56 = cp_3.f_10.clone();
t_57 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a0)) };
t_58 = cp_3.f_12.clone();
t_59 = cp_3.f_13.clone();
t_60 = Tstrata_storage_api_jobs_Job { f_0: t_46, f_1: t_47, f_2: t_48, f_3: t_49, f_4: t_50, f_5: t_51, f_6: t_52, f_7: t_53, f_8: t_54, f_9: t_55, f_10: t_56, f_11: t_57, f_12: t_58, f_13: t_59 };
r_156 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C0(t_60)) };
}
__nm_Tstrata_storage_api_jobs_JobReport::C1(__f0, __f1) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
t_63 = k_strata_storage_api_jobs_report_fails_job_e7dd9474_u(cp_3.clone(), cp_45);
if (t_63) != 0 {
t_64 = cp_3.f_0.clone();
t_65 = cp_3.f_1.clone();
t_66 = cp_3.f_2.clone();
t_67 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C3) };
t_68 = cp_3.f_4.clone();
t_69 = cp_3.f_5.clone();
t_70 = cp_3.f_6.clone();
t_71 = cp_3.f_7.clone();
t_72 = cp_3.f_8.clone();
t_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_74 = cp_3.f_10.clone();
t_75 = cp_3.f_6.clone();
t_76 = __nm_bofu(((t_75) as u128));
t_77 = __nm_bdec(t_76);
t_78 = __nm_cat(&*(Arc::<str>::from("attempt ")), &*(t_77));
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(": ")));
t_80 = k_strata_storage_api_jobs_clip_error_c00d0455(v_61.clone());
t_81 = __nm_cat(&*(t_79), &*(t_80));
t_82 = { let mut __t = t_74; let __v = t_81; __nm_push("strata.storage_api.jobs.apply_report", &mut __t, __v); __t };
t_83 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a0)) };
t_84 = cp_3.f_7.clone();
t_85 = t_84.f_0.clone();
t_86 = cp_3.f_6.clone();
t_87 = (((t_85) <= (t_86)) as u8);
if (t_87) != 0 {
r_88 = Arc::<str>::from("attempts-exhausted");
} else {
r_88 = k_strata_storage_api_jobs_clip_error_c00d0455(v_61);
}
t_89 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(r_88)) };
t_90 = cp_3.f_13.clone();
t_91 = Tstrata_storage_api_jobs_Job { f_0: t_64, f_1: t_65, f_2: t_66, f_3: t_67, f_4: t_68, f_5: t_69, f_6: t_70, f_7: t_71, f_8: t_72, f_9: t_73, f_10: t_82, f_11: t_83, f_12: t_89, f_13: t_90 };
r_127 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C0(t_91)) };
} else {
t_92 = cp_3.f_0.clone();
t_93 = cp_3.f_1.clone();
t_94 = cp_3.f_2.clone();
t_95 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_96 = a0.f_0.clone();
t_97 = __nm_bofs(((t_96) as i128));
t_98 = cp_3.f_7.clone();
t_99 = cp_3.f_6.clone();
t_100 = k_strata_storage_api_jobs_retry_delay_ms_a79e0e96_u(t_98, t_99);
t_101 = __nm_bofs(((t_100) as i128));
t_102 = __nm_badd(t_97, t_101);
t_103 = Big::S(-9223372036854775808i64);
t_104 = k_std_int_max_e3d80f03_u(t_102, t_103);
t_105 = Big::S(9223372036854775807i64);
t_106 = k_std_int_min_dc475d91_u(t_104, t_105);
if (((__nm_blt(t_106.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_106.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_report", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_107 = ((__nm_btos(t_106)) as i64);
t_108 = Tstrata_types_Timestamp { f_0: t_107 };
t_109 = cp_3.f_5.clone();
t_110 = cp_3.f_6.clone();
t_111 = cp_3.f_7.clone();
t_112 = cp_3.f_8.clone();
t_113 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_114 = cp_3.f_10.clone();
t_115 = cp_3.f_6.clone();
t_116 = __nm_bofu(((t_115) as u128));
t_117 = __nm_bdec(t_116);
t_118 = __nm_cat(&*(Arc::<str>::from("attempt ")), &*(t_117));
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(": ")));
t_120 = k_strata_storage_api_jobs_clip_error_c00d0455(v_61);
t_121 = __nm_cat(&*(t_119), &*(t_120));
t_122 = { let mut __t = t_114; let __v = t_121; __nm_push("strata.storage_api.jobs.apply_report", &mut __t, __v); __t };
t_123 = cp_3.f_11.clone();
t_124 = cp_3.f_12.clone();
t_125 = cp_3.f_13.clone();
t_126 = Tstrata_storage_api_jobs_Job { f_0: t_92, f_1: t_93, f_2: t_94, f_3: t_95, f_4: t_108, f_5: t_109, f_6: t_110, f_7: t_111, f_8: t_112, f_9: t_113, f_10: t_122, f_11: t_123, f_12: t_124, f_13: t_125 };
r_127 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C0(t_126)) };
}
r_156 = r_127;
}
__nm_Tstrata_storage_api_jobs_JobReport::C2(__f0) => {
v_128 = __f0.clone();
t_129 = cp_3.f_0.clone();
t_130 = cp_3.f_1.clone();
t_131 = cp_3.f_2.clone();
t_132 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_133 = v_128.f_0.clone();
t_134 = __nm_bofs(((t_133) as i128));
t_135 = a0.f_0.clone();
t_136 = __nm_bofs(((t_135) as i128));
t_137 = k_std_int_max_e3d80f03_u(t_134, t_136);
if (((__nm_blt(t_137.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_137.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_report", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_138 = ((__nm_btos(t_137)) as i64);
t_139 = Tstrata_types_Timestamp { f_0: t_138 };
t_140 = cp_3.f_5.clone();
t_141 = cp_3.f_6.clone();
t_142 = __nm_bofu(((t_141) as u128));
t_143 = Big::S(1i64);
t_144 = __nm_bsub(t_142, t_143);
t_145 = Big::S(0i64);
t_146 = k_std_int_max_e3d80f03_u(t_144, t_145);
if (((__nm_blt(t_146.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_146.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_report", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_147 = ((__nm_btos(t_146)) as u32);
t_148 = cp_3.f_7.clone();
t_149 = cp_3.f_8.clone();
t_150 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_151 = cp_3.f_10.clone();
t_152 = cp_3.f_11.clone();
t_153 = cp_3.f_12.clone();
t_154 = cp_3.f_13.clone();
t_155 = Tstrata_storage_api_jobs_Job { f_0: t_129, f_1: t_130, f_2: t_131, f_3: t_132, f_4: t_139, f_5: t_140, f_6: t_147, f_7: t_148, f_8: t_149, f_9: t_150, f_10: t_151, f_11: t_152, f_12: t_153, f_13: t_154 };
r_156 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C0(t_155)) };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
}
r_158 = r_157;
}
r_159 = r_158;
}
return r_159;
}

pub fn k_strata_storage_api_jobs_apply_report_2facb42d_u(mut a0: Tstrata_storage_api_jobs_Job, mut a1: u64, mut a2: Tstrata_storage_api_jobs_JobReport, mut a3: Tstrata_types_Timestamp) -> Tstrata_types_Result_3f5a2dfb {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_1: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u64 = 0u64;
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_24: i64 = 0i64;
let mut t_25: Big = Big::default();
let mut t_26: i64 = 0i64;
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_30: i64 = 0i64;
let mut t_31: Big = Big::default();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: i64 = 0i64;
let mut t_36: Big = Big::default();
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_43: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_44: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_45: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_46: u32 = 0u32;
let mut t_47: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_52: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut v_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_61: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_62: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_63: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_64: u32 = 0u32;
let mut t_65: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_66: u64 = 0u64;
let mut t_67: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_68: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_69: u32 = 0u32;
let mut t_70: Big = Big::default();
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_77: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_78: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_79: u32 = 0u32;
let mut t_80: u32 = 0u32;
let mut t_81: u8 = 0u8;
let mut r_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_84: u64 = 0u64;
let mut t_85: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_89: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_90: i64 = 0i64;
let mut t_91: Big = Big::default();
let mut t_92: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_93: u32 = 0u32;
let mut t_94: i64 = 0i64;
let mut t_95: Big = Big::default();
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: Big = Big::default();
let mut t_99: Big = Big::default();
let mut t_100: Big = Big::default();
let mut t_101: i64 = 0i64;
let mut t_102: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_103: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_104: u32 = 0u32;
let mut t_105: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_106: u64 = 0u64;
let mut t_107: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_108: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_109: u32 = 0u32;
let mut t_110: Big = Big::default();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_117: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_118: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_119: u64 = 0u64;
let mut t_120: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut r_121: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
let mut v_122: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_126: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_127: i64 = 0i64;
let mut t_128: Big = Big::default();
let mut t_129: i64 = 0i64;
let mut t_130: Big = Big::default();
let mut t_131: Big = Big::default();
let mut t_132: i64 = 0i64;
let mut t_133: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_134: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_135: u32 = 0u32;
let mut t_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: Big = Big::default();
let mut t_139: Big = Big::default();
let mut t_140: Big = Big::default();
let mut t_141: u32 = 0u32;
let mut t_142: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_145: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_146: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_147: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_148: u64 = 0u64;
let mut t_149: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut r_150: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
let mut r_151: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
let mut r_152: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
let mut r_153: Tstrata_types_Result_3f5a2dfb = Tstrata_types_Result_3f5a2dfb::__nm_zero();
t_0 = a0.f_3.clone();
t_1 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
t_2 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_0, t_1);
t_3 = ((t_2) ^ (1u8));
if (t_3) != 0 {
t_4 = a0.f_0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("job ")), &*(t_4));
t_6 = __nm_cat(&*(t_5), &*(Arc::<str>::from(" is ")));
t_7 = a0.f_3.clone();
t_8 = k_strata_storage_api_jobs_JobState_as_str_9bd116a9(t_7);
t_9 = __nm_cat(&*(t_6), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(", not leased: the report is refused")));
r_153 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C1(t_10)) };
} else {
t_11 = a0.f_8.clone();
t_12 = (((a1) == (t_11)) as u8);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
t_14 = __nm_bofu(((a1) as u128));
t_15 = __nm_bdec(t_14);
t_16 = __nm_cat(&*(Arc::<str>::from("the lease token ")), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(" is superseded by ")));
t_18 = a0.f_8.clone();
t_19 = __nm_bofu(((t_18) as u128));
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(&*(t_17), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(" (SCH-011)")));
r_152 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C1(t_22)) };
} else {
t_23 = a0.f_4.clone();
t_24 = t_23.f_0.clone();
t_25 = __nm_bofs(((t_24) as i128));
t_26 = a3.f_0.clone();
t_27 = __nm_bofs(((t_26) as i128));
t_28 = __nm_blt(t_25, t_27);
if (t_28) != 0 {
t_29 = a0.f_4.clone();
t_30 = t_29.f_0.clone();
t_31 = __nm_bofs(((t_30) as i128));
t_32 = __nm_bdec(t_31);
t_33 = __nm_cat(&*(Arc::<str>::from("the lease expired at ")), &*(t_32));
t_34 = __nm_cat(&*(t_33), &*(Arc::<str>::from(" before the result was reported at ")));
t_35 = a3.f_0.clone();
t_36 = __nm_bofs(((t_35) as i128));
t_37 = __nm_bdec(t_36);
t_38 = __nm_cat(&*(t_34), &*(t_37));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from(" (SCH-1526)")));
r_151 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C1(t_39)) };
} else {
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_JobReport::C0 => {
t_40 = a0.f_0.clone();
t_41 = a0.f_1.clone();
t_42 = a0.f_2.clone();
t_43 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C2) };
t_44 = a0.f_4.clone();
t_45 = a0.f_5.clone();
t_46 = a0.f_6.clone();
t_47 = a0.f_7.clone();
t_48 = a0.f_8.clone();
t_49 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_50 = a0.f_10.clone();
t_51 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a3)) };
t_52 = a0.f_12.clone();
t_53 = a0.f_13.clone();
t_54 = Tstrata_storage_api_jobs_Job { f_0: t_40, f_1: t_41, f_2: t_42, f_3: t_43, f_4: t_44, f_5: t_45, f_6: t_46, f_7: t_47, f_8: t_48, f_9: t_49, f_10: t_50, f_11: t_51, f_12: t_52, f_13: t_53 };
r_150 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C0(t_54)) };
}
__nm_Tstrata_storage_api_jobs_JobReport::C1(__f0, __f1) => {
v_55 = __f0.clone();
v_56 = __f1.clone();
t_57 = k_strata_storage_api_jobs_report_fails_job_e7dd9474_u(a0.clone(), a2);
if (t_57) != 0 {
t_58 = a0.f_0.clone();
t_59 = a0.f_1.clone();
t_60 = a0.f_2.clone();
t_61 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C3) };
t_62 = a0.f_4.clone();
t_63 = a0.f_5.clone();
t_64 = a0.f_6.clone();
t_65 = a0.f_7.clone();
t_66 = a0.f_8.clone();
t_67 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_68 = a0.f_10.clone();
t_69 = a0.f_6.clone();
t_70 = __nm_bofu(((t_69) as u128));
t_71 = __nm_bdec(t_70);
t_72 = __nm_cat(&*(Arc::<str>::from("attempt ")), &*(t_71));
t_73 = __nm_cat(&*(t_72), &*(Arc::<str>::from(": ")));
t_74 = k_strata_storage_api_jobs_clip_error_c00d0455(v_55.clone());
t_75 = __nm_cat(&*(t_73), &*(t_74));
t_76 = { let mut __t = t_68; let __v = t_75; __nm_push("strata.storage_api.jobs.apply_report", &mut __t, __v); __t };
t_77 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a3)) };
t_78 = a0.f_7.clone();
t_79 = t_78.f_0.clone();
t_80 = a0.f_6.clone();
t_81 = (((t_79) <= (t_80)) as u8);
if (t_81) != 0 {
r_82 = Arc::<str>::from("attempts-exhausted");
} else {
r_82 = k_strata_storage_api_jobs_clip_error_c00d0455(v_55);
}
t_83 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(r_82)) };
t_84 = a0.f_13.clone();
t_85 = Tstrata_storage_api_jobs_Job { f_0: t_58, f_1: t_59, f_2: t_60, f_3: t_61, f_4: t_62, f_5: t_63, f_6: t_64, f_7: t_65, f_8: t_66, f_9: t_67, f_10: t_76, f_11: t_77, f_12: t_83, f_13: t_84 };
r_121 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C0(t_85)) };
} else {
t_86 = a0.f_0.clone();
t_87 = a0.f_1.clone();
t_88 = a0.f_2.clone();
t_89 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_90 = a3.f_0.clone();
t_91 = __nm_bofs(((t_90) as i128));
t_92 = a0.f_7.clone();
t_93 = a0.f_6.clone();
t_94 = k_strata_storage_api_jobs_retry_delay_ms_a79e0e96_u(t_92, t_93);
t_95 = __nm_bofs(((t_94) as i128));
t_96 = __nm_badd(t_91, t_95);
t_97 = Big::S(-9223372036854775808i64);
t_98 = k_std_int_max_e3d80f03_u(t_96, t_97);
t_99 = Big::S(9223372036854775807i64);
t_100 = k_std_int_min_dc475d91_u(t_98, t_99);
if (((__nm_blt(t_100.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_100.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_report", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_101 = ((__nm_btos(t_100)) as i64);
t_102 = Tstrata_types_Timestamp { f_0: t_101 };
t_103 = a0.f_5.clone();
t_104 = a0.f_6.clone();
t_105 = a0.f_7.clone();
t_106 = a0.f_8.clone();
t_107 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_108 = a0.f_10.clone();
t_109 = a0.f_6.clone();
t_110 = __nm_bofu(((t_109) as u128));
t_111 = __nm_bdec(t_110);
t_112 = __nm_cat(&*(Arc::<str>::from("attempt ")), &*(t_111));
t_113 = __nm_cat(&*(t_112), &*(Arc::<str>::from(": ")));
t_114 = k_strata_storage_api_jobs_clip_error_c00d0455(v_55);
t_115 = __nm_cat(&*(t_113), &*(t_114));
t_116 = { let mut __t = t_108; let __v = t_115; __nm_push("strata.storage_api.jobs.apply_report", &mut __t, __v); __t };
t_117 = a0.f_11.clone();
t_118 = a0.f_12.clone();
t_119 = a0.f_13.clone();
t_120 = Tstrata_storage_api_jobs_Job { f_0: t_86, f_1: t_87, f_2: t_88, f_3: t_89, f_4: t_102, f_5: t_103, f_6: t_104, f_7: t_105, f_8: t_106, f_9: t_107, f_10: t_116, f_11: t_117, f_12: t_118, f_13: t_119 };
r_121 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C0(t_120)) };
}
r_150 = r_121;
}
__nm_Tstrata_storage_api_jobs_JobReport::C2(__f0) => {
v_122 = __f0.clone();
t_123 = a0.f_0.clone();
t_124 = a0.f_1.clone();
t_125 = a0.f_2.clone();
t_126 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_127 = v_122.f_0.clone();
t_128 = __nm_bofs(((t_127) as i128));
t_129 = a3.f_0.clone();
t_130 = __nm_bofs(((t_129) as i128));
t_131 = k_std_int_max_e3d80f03_u(t_128, t_130);
if (((__nm_blt(t_131.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_131.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_report", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_132 = ((__nm_btos(t_131)) as i64);
t_133 = Tstrata_types_Timestamp { f_0: t_132 };
t_134 = a0.f_5.clone();
t_135 = a0.f_6.clone();
t_136 = __nm_bofu(((t_135) as u128));
t_137 = Big::S(1i64);
t_138 = __nm_bsub(t_136, t_137);
t_139 = Big::S(0i64);
t_140 = k_std_int_max_e3d80f03_u(t_138, t_139);
if (((__nm_blt(t_140.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_140.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_report", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_141 = ((__nm_btos(t_140)) as u32);
t_142 = a0.f_7.clone();
t_143 = a0.f_8.clone();
t_144 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_145 = a0.f_10.clone();
t_146 = a0.f_11.clone();
t_147 = a0.f_12.clone();
t_148 = a0.f_13.clone();
t_149 = Tstrata_storage_api_jobs_Job { f_0: t_123, f_1: t_124, f_2: t_125, f_3: t_126, f_4: t_133, f_5: t_134, f_6: t_141, f_7: t_142, f_8: t_143, f_9: t_144, f_10: t_145, f_11: t_146, f_12: t_147, f_13: t_148 };
r_150 = Tstrata_types_Result_3f5a2dfb { v: Arc::new(__nm_Tstrata_types_Result_3f5a2dfb::C0(t_149)) };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_150;
}
r_152 = r_151;
}
r_153 = r_152;
}
return r_153;
}

pub fn k_strata_storage_api_jobs_apply_retry_20ab5837(mut a0: Tstrata_storage_api_jobs_Job) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_storage_api_jobs_JobChange { k_strata_storage_api_jobs_apply_retry_20ab5837_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange>) };
}

pub fn k_strata_storage_api_jobs_apply_retry_20ab5837_l_0(mut cp_1: Tstrata_storage_api_jobs_Job, mut a0: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange {
let mut t_2: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_3: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_8: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_10: u32 = 0u32;
let mut t_11: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_12: u32 = 0u32;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u32 = 0u32;
let mut t_19: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_23: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut r_27: Tstrata_storage_api_jobs_JobChange = Tstrata_storage_api_jobs_JobChange::__nm_zero();
t_2 = cp_1.f_3.clone();
t_3 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C3) };
t_4 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_2, t_3);
if (t_4) != 0 {
t_5 = cp_1.f_0.clone();
t_6 = cp_1.f_1.clone();
t_7 = cp_1.f_2.clone();
t_8 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_9 = cp_1.f_5.clone();
t_10 = cp_1.f_6.clone();
t_11 = cp_1.f_7.clone();
t_12 = t_11.f_0.clone();
t_13 = __nm_bofu(((t_12) as u128));
t_14 = Big::S(1i64);
t_15 = __nm_badd(t_13, t_14);
t_16 = Big::S(4294967295i64);
t_17 = k_std_int_min_dc475d91_u(t_15, t_16);
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_17.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_retry", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_18 = ((__nm_btos(t_17)) as u32);
t_19 = Tstrata_storage_api_jobs_RetryPolicy { f_0: t_18, ..t_11 };
t_20 = cp_1.f_8.clone();
t_21 = cp_1.f_9.clone();
t_22 = cp_1.f_10.clone();
t_23 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
t_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_25 = cp_1.f_13.clone();
t_26 = Tstrata_storage_api_jobs_Job { f_0: t_5, f_1: t_6, f_2: t_7, f_3: t_8, f_4: a0, f_5: t_9, f_6: t_10, f_7: t_19, f_8: t_20, f_9: t_21, f_10: t_22, f_11: t_23, f_12: t_24, f_13: t_25 };
r_27 = Tstrata_storage_api_jobs_JobChange { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobChange::C2(t_26)) };
} else {
r_27 = Tstrata_storage_api_jobs_JobChange { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobChange::C1(cp_1)) };
}
return r_27;
}

pub fn k_strata_storage_api_jobs_apply_retry_20ab5837_u(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_JobChange {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_1: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_6: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_8: u32 = 0u32;
let mut t_9: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_10: u32 = 0u32;
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u32 = 0u32;
let mut t_17: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_21: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_22: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: Tstrata_storage_api_jobs_Job = Tstrata_storage_api_jobs_Job::__nm_zero();
let mut r_25: Tstrata_storage_api_jobs_JobChange = Tstrata_storage_api_jobs_JobChange::__nm_zero();
t_0 = a0.f_3.clone();
t_1 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C3) };
t_2 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_0, t_1);
if (t_2) != 0 {
t_3 = a0.f_0.clone();
t_4 = a0.f_1.clone();
t_5 = a0.f_2.clone();
t_6 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_7 = a0.f_5.clone();
t_8 = a0.f_6.clone();
t_9 = a0.f_7.clone();
t_10 = t_9.f_0.clone();
t_11 = __nm_bofu(((t_10) as u128));
t_12 = Big::S(1i64);
t_13 = __nm_badd(t_11, t_12);
t_14 = Big::S(4294967295i64);
t_15 = k_std_int_min_dc475d91_u(t_13, t_14);
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_15.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.apply_retry", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_16 = ((__nm_btos(t_15)) as u32);
t_17 = Tstrata_storage_api_jobs_RetryPolicy { f_0: t_16, ..t_9 };
t_18 = a0.f_8.clone();
t_19 = a0.f_9.clone();
t_20 = a0.f_10.clone();
t_21 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
t_22 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_23 = a0.f_13.clone();
t_24 = Tstrata_storage_api_jobs_Job { f_0: t_3, f_1: t_4, f_2: t_5, f_3: t_6, f_4: a1, f_5: t_7, f_6: t_8, f_7: t_17, f_8: t_18, f_9: t_19, f_10: t_20, f_11: t_21, f_12: t_22, f_13: t_23 };
r_25 = Tstrata_storage_api_jobs_JobChange { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobChange::C2(t_24)) };
} else {
r_25 = Tstrata_storage_api_jobs_JobChange { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobChange::C1(a0)) };
}
return r_25;
}

pub fn k_strata_storage_api_jobs_awaits_decision_601e1f52(mut a0: Tstrata_storage_api_jobs_StepRecord) -> u8 {
let mut t_0: Tstrata_storage_api_jobs_StepState = Tstrata_storage_api_jobs_StepState::__nm_zero();
let mut t_1: Tstrata_storage_api_jobs_StepState = Tstrata_storage_api_jobs_StepState::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstd_Option_80385f61 = Tstd_Option_80385f61::__nm_zero();
let mut v_4: Tstrata_storage_api_jobs_ApprovalRecord = Tstrata_storage_api_jobs_ApprovalRecord::__nm_zero();
let mut t_5: Tstd_Option_7baa9830 = Tstd_Option_7baa9830::__nm_zero();
let mut v_6: Tstrata_storage_api_jobs_ApprovalDecision = Tstrata_storage_api_jobs_ApprovalDecision::__nm_zero();
let mut r_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
t_0 = a0.f_3.clone();
t_1 = Tstrata_storage_api_jobs_StepState { v: Arc::new(__nm_Tstrata_storage_api_jobs_StepState::C2) };
t_2 = k_strata_storage_api_jobs_StepState_eq_48309e53_u(t_0, t_1);
t_3 = a0.f_9.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_80385f61::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_80385f61::C1(__f0) => {
v_4 = __f0.clone();
t_5 = v_4.f_5.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_7baa9830::C0 => {
r_7 = 1u8;
}
__nm_Tstd_Option_7baa9830::C1(__f0) => {
v_6 = __f0.clone();
r_7 = 0u8;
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
return ((t_2) & (r_8));
}

pub fn k_strata_storage_api_jobs_clip_error_c00d0455(mut a0: Arc<str>) -> Arc<str> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut x_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
let mut x_25: u8 = 0u8;
let mut r_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: u64 = 0u64;
let mut r_29: Arc<str> = Arc::<str>::from("");
x_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_1 = Big::S(512i64);
t_2 = __nm_ble(x_0.clone(), t_1);
if (t_2) != 0 {
r_29 = a0;
} else {
t_3 = Big::S(0i64);
t_4 = Big::S(0i64);
t_5 = Big::S(512i64);
t_6 = Big::S(1i64);
t_7 = __nm_badd(t_5, t_6);
t_8 = k_std_array_range_b5e8a0dd_u(t_4, t_7);
t_9 = Big::S(0i64);
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.storage_api.jobs.clip_error");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
t_15 = __nm_ble(x_0.clone(), t_11.clone());
if (t_15) != 0 {
r_24 = 1u8;
} else {
t_16 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_16, t_11.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.clip_error", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_17 = __nm_sbat(&*(a0.clone()), ((__nm_btos(t_11.clone())) as u64));
x_18 = __nm_bofu(((t_17) as u128));
t_19 = Big::S(128i64);
t_20 = __nm_ble(t_19, x_18.clone());
t_21 = Big::S(191i64);
t_22 = __nm_ble(x_18, t_21);
t_23 = ((t_20) & (t_22));
r_24 = ((t_23) ^ (1u8));
}
x_25 = r_24;
if (x_25) != 0 {
r_26 = t_11;
} else {
r_26 = t_10;
}
t_10 = r_26;
t_12 = (t_12).wrapping_add(1u64);
}
t_27 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_27.clone(), t_3.clone()), t_10.clone())))))))) != 0 {
__nm_fail("strata.storage_api.jobs.clip_error", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_28 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(t_10.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_28)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.jobs.clip_error", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_29 = __nm_sslice(&*(a0), ((__nm_btos(t_3)) as u64), ((__nm_btos(t_10)) as u64));
}
return r_29;
}

pub fn k_strata_storage_api_jobs_decision_conflic_fb4e7e63(mut a0: u8) -> Tstrata_storage_api_StoreError {
let mut t_0: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_1: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_2: Tstd_Option_e0e5a386 = Tstd_Option_e0e5a386::__nm_zero();
t_0 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) };
t_1 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) };
t_2 = Tstd_Option_e0e5a386 { v: Arc::new(__nm_Tstd_Option_e0e5a386::C0) };
return Tstrata_storage_api_StoreError { v: Arc::new(__nm_Tstrata_storage_api_StoreError::C0(t_0, t_1, t_2)) };
}

pub fn k_strata_storage_api_jobs_declined_record_5e011a9b_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_AutomationDecline, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_ExceptionRecord {
let mut t_0: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut r_1: Arc<str> = Arc::<str>::from("");
let mut x_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: u8 = 0u8;
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut x_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut r_27: u8 = 0u8;
let mut x_28: u8 = 0u8;
let mut r_29: Big = Big::default();
let mut x_30: Big = Big::default();
let mut t_31: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_32: Big = Big::default();
let mut t_33: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_39: Big = Big::default();
let mut t_40: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_45: Big = Big::default();
let mut t_46: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_53: Big = Big::default();
let mut t_54: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: u64 = 0u64;
let mut t_58: Big = Big::default();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_62: Big = Big::default();
let mut t_63: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_69: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_70: Tstd_Option_c283ed13 = Tstd_Option_c283ed13::__nm_zero();
let mut t_71: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_72: Tstd_Option_95a49c0d = Tstd_Option_95a49c0d::__nm_zero();
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_74: Tstd_Option_aee9d329 = Tstd_Option_aee9d329::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_77: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_78: u32 = 0u32;
let mut t_79: Big = Big::default();
let mut t_80: u64 = 0u64;
let mut t_81: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u64 = 0u64;
let mut t_86: Arc<str> = Arc::<str>::from("");
t_0 = a1.f_4.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_AutomationExceptionReason::C0 => {
r_1 = Arc::<str>::from("hop-limit");
}
__nm_Tstrata_types_AutomationExceptionReason::C1 => {
r_1 = Arc::<str>::from("job-quota");
}
__nm_Tstrata_types_AutomationExceptionReason::C2 => {
r_1 = Arc::<str>::from("run-as-suspended");
}
__nm_Tstrata_types_AutomationExceptionReason::C3 => {
r_1 = Arc::<str>::from("automation-inactive");
}
__nm_Tstrata_types_AutomationExceptionReason::C4 => {
r_1 = Arc::<str>::from("automation-removed");
}
__nm_Tstrata_types_AutomationExceptionReason::C5 => {
r_1 = Arc::<str>::from("run-key-repeated");
}
__nm_Tstrata_types_AutomationExceptionReason::C6 => {
r_1 = Arc::<str>::from("condition-failed");
}
__nm_Tstrata_types_AutomationExceptionReason::C7 => {
r_1 = Arc::<str>::from("event-parked");
}
__nm_Tstrata_types_AutomationExceptionReason::C8 => {
r_1 = Arc::<str>::from("attempts-exhausted");
}
__nm_Tstrata_types_AutomationExceptionReason::C9 => {
r_1 = Arc::<str>::from("definition-changed");
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
t_3 = a1.f_5.clone();
x_4 = __nm_bofu(((__nm_sblen(&*(t_3))) as u128));
t_5 = Big::S(0i64);
t_6 = Big::S(256i64);
t_7 = k_std_int_min_dc475d91_u(x_4.clone(), t_6);
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_7, t_8);
t_10 = k_std_array_range_b5e8a0dd_u(t_5, t_9);
t_11 = Big::S(0i64);
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.storage_api.jobs.declined_record");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
t_17 = __nm_ble(x_4.clone(), t_13.clone());
if (t_17) != 0 {
r_27 = 1u8;
} else {
t_18 = a1.f_5.clone();
t_19 = __nm_bofu(((__nm_sblen(&*(t_18.clone()))) as u128));
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_ble(t_19, t_13.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.declined_record", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
t_20 = __nm_sbat(&*(t_18), ((__nm_btos(t_13.clone())) as u64));
x_21 = __nm_bofu(((t_20) as u128));
t_22 = Big::S(128i64);
t_23 = __nm_ble(t_22, x_21.clone());
t_24 = Big::S(191i64);
t_25 = __nm_ble(x_21, t_24);
t_26 = ((t_23) & (t_25));
r_27 = ((t_26) ^ (1u8));
}
x_28 = r_27;
if (x_28) != 0 {
r_29 = t_13;
} else {
r_29 = t_12;
}
t_12 = r_29;
t_14 = (t_14).wrapping_add(1u64);
}
x_30 = t_12;
t_31 = Arc::new(Vec::<Big>::new());
t_32 = Big::S(0i64);
t_33 = { let mut __t = t_31; let __v = t_32; __nm_push("strata.storage_api.jobs.declined_record", &mut __t, __v); __t };
t_34 = k_std_unicode_encode_7dd1ca56(t_33);
t_35 = __nm_cat(&*(Arc::<str>::from("strata/automation-exception/v1")), &*(t_34));
t_36 = a0.f_0.clone();
t_37 = __nm_cat(&*(t_35), &*(t_36));
t_38 = Arc::new(Vec::<Big>::new());
t_39 = Big::S(0i64);
t_40 = { let mut __t = t_38; let __v = t_39; __nm_push("strata.storage_api.jobs.declined_record", &mut __t, __v); __t };
t_41 = k_std_unicode_encode_7dd1ca56(t_40);
t_42 = __nm_cat(&*(t_37), &*(t_41));
t_43 = __nm_cat(&*(t_42), &*(Arc::<str>::from("declined")));
t_44 = Arc::new(Vec::<Big>::new());
t_45 = Big::S(0i64);
t_46 = { let mut __t = t_44; let __v = t_45; __nm_push("strata.storage_api.jobs.declined_record", &mut __t, __v); __t };
t_47 = k_std_unicode_encode_7dd1ca56(t_46);
t_48 = __nm_cat(&*(t_43), &*(t_47));
t_49 = a1.f_0.clone();
t_50 = t_49.f_0.clone();
t_51 = __nm_cat(&*(t_48), &*(t_50));
t_52 = Arc::new(Vec::<Big>::new());
t_53 = Big::S(0i64);
t_54 = { let mut __t = t_52; let __v = t_53; __nm_push("strata.storage_api.jobs.declined_record", &mut __t, __v); __t };
t_55 = k_std_unicode_encode_7dd1ca56(t_54);
t_56 = __nm_cat(&*(t_51), &*(t_55));
t_57 = a1.f_2.clone();
t_58 = __nm_bofu(((t_57) as u128));
t_59 = __nm_bdec(t_58);
t_60 = __nm_cat(&*(t_56), &*(t_59));
t_61 = Arc::new(Vec::<Big>::new());
t_62 = Big::S(0i64);
t_63 = { let mut __t = t_61; let __v = t_62; __nm_push("strata.storage_api.jobs.declined_record", &mut __t, __v); __t };
t_64 = k_std_unicode_encode_7dd1ca56(t_63);
t_65 = __nm_cat(&*(t_60), &*(t_64));
t_66 = __nm_cat(&*(t_65), &*(x_2.clone()));
t_67 = k_strata_storage_api_jobs_derived_uuid_26abdd79(t_66);
t_68 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C0) };
t_69 = a1.f_0.clone();
t_70 = Tstd_Option_c283ed13 { v: Arc::new(__nm_Tstd_Option_c283ed13::C1(t_69)) };
t_71 = a1.f_1.clone();
t_72 = Tstd_Option_95a49c0d { v: Arc::new(__nm_Tstd_Option_95a49c0d::C1(t_71)) };
t_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_74 = Tstd_Option_aee9d329 { v: Arc::new(__nm_Tstd_Option_aee9d329::C0) };
t_75 = a1.f_2.clone();
t_76 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_75)) };
t_77 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_78 = a1.f_3.clone();
t_79 = __nm_bofu(((t_78) as u128));
if (((__nm_blt(t_79.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_79.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.declined_record", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_80 = ((__nm_btos(t_79)) as u64);
t_81 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_80)) };
t_82 = a1.f_5.clone();
t_83 = Big::S(0i64);
t_84 = __nm_bofu(((__nm_sblen(&*(t_82.clone()))) as u128));
if (((__nm_blt(t_83.clone(), Big::S(0i64))) | (((__nm_blt(x_30.clone(), Big::S(0i64))) | (((__nm_blt(t_84.clone(), t_83.clone())) | (__nm_blt(__nm_bsub(t_84.clone(), t_83.clone()), x_30.clone())))))))) != 0 {
__nm_fail("strata.storage_api.jobs.declined_record", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_85 = (((__nm_btos(t_83.clone())) as u64)).wrapping_add(((__nm_btos(x_30.clone())) as u64));
if ((((((__nm_sbound(&*(t_82.clone()), ((__nm_btos(t_83.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_82.clone()), t_85)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.jobs.declined_record", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_86 = __nm_sslice(&*(t_82), ((__nm_btos(t_83)) as u64), ((__nm_btos(x_30)) as u64));
return Tstrata_storage_api_jobs_ExceptionRecord { f_0: t_67, f_1: t_68, f_2: x_2, f_3: t_70, f_4: t_72, f_5: t_73, f_6: t_74, f_7: t_76, f_8: t_77, f_9: t_81, f_10: a2, f_11: t_86, f_12: 1u8, f_13: 0u64 };
}

pub fn k_strata_storage_api_jobs_derived_uuid_26abdd79(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Big = Big::default();
let mut x_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut x_6: u8 = 0u8;
let mut x_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: u8 = 0u8;
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut r_12: Big = Big::default();
let mut x_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut r_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Arc<str> = Arc::<str>::from("");
let mut r_24: Arc<str> = Arc::<str>::from("");
let mut x_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u64 = 0u64;
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u64 = 0u64;
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u64 = 0u64;
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Big = Big::default();
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: u64 = 0u64;
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Big = Big::default();
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: u64 = 0u64;
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut x_60: Arc<str> = Arc::<str>::from("");
t_0 = k_std_str_bytes_33c0a508(a0);
x_1 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_0);
t_2 = Big::S(32i64);
x_3 = k_std_str_prefix_chars_8554a0ae_u(x_1, t_2);
t_4 = Big::S(16i64);
t_5 = __nm_bofu(((__nm_sblen(&*(x_3.clone()))) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (__nm_ble(t_5, t_4.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.byteAt: index out of range")));
} else {
}
x_6 = __nm_sbat(&*(x_3.clone()), ((__nm_btos(t_4)) as u64));
x_7 = __nm_bofu(((x_6) as u128));
t_8 = Big::S(57i64);
t_9 = __nm_ble(x_7.clone(), t_8);
if (t_9) != 0 {
t_10 = Big::S(48i64);
r_12 = __nm_bsub(x_7, t_10);
} else {
t_11 = Big::S(87i64);
r_12 = __nm_bsub(x_7, t_11);
}
x_13 = r_12;
t_14 = Big::S(4i64);
x_15 = k_std_int_rem_euclid_cb15806e_u(x_13, t_14);
t_16 = Big::S(0i64);
t_17 = __nm_beq(x_15.clone(), t_16);
if (t_17) != 0 {
r_24 = Arc::<str>::from("8");
} else {
t_18 = Big::S(1i64);
t_19 = __nm_beq(x_15.clone(), t_18);
if (t_19) != 0 {
r_23 = Arc::<str>::from("9");
} else {
t_20 = Big::S(2i64);
t_21 = __nm_beq(x_15, t_20);
if (t_21) != 0 {
r_22 = Arc::<str>::from("a");
} else {
r_22 = Arc::<str>::from("b");
}
r_23 = r_22;
}
r_24 = r_23;
}
x_25 = r_24;
t_26 = Big::S(0i64);
t_27 = Big::S(8i64);
t_28 = __nm_bofu(((__nm_sblen(&*(x_3.clone()))) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), Big::S(0i64))) | (((__nm_blt(t_28.clone(), t_26.clone())) | (__nm_blt(__nm_bsub(t_28.clone(), t_26.clone()), t_27.clone())))))))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_29 = (((__nm_btos(t_26.clone())) as u64)).wrapping_add(((__nm_btos(t_27.clone())) as u64));
if ((((((__nm_sbound(&*(x_3.clone()), ((__nm_btos(t_26.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_3.clone()), t_29)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_30 = __nm_sslice(&*(x_3.clone()), ((__nm_btos(t_26)) as u64), ((__nm_btos(t_27)) as u64));
t_31 = __nm_cat(&*(t_30), &*(Arc::<str>::from("-")));
t_32 = Big::S(8i64);
t_33 = Big::S(4i64);
t_34 = __nm_bofu(((__nm_sblen(&*(x_3.clone()))) as u128));
if (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), t_32.clone())) | (__nm_blt(__nm_bsub(t_34.clone(), t_32.clone()), t_33.clone())))))))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_35 = (((__nm_btos(t_32.clone())) as u64)).wrapping_add(((__nm_btos(t_33.clone())) as u64));
if ((((((__nm_sbound(&*(x_3.clone()), ((__nm_btos(t_32.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_3.clone()), t_35)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_36 = __nm_sslice(&*(x_3.clone()), ((__nm_btos(t_32)) as u64), ((__nm_btos(t_33)) as u64));
t_37 = __nm_cat(&*(t_31), &*(t_36));
t_38 = __nm_cat(&*(t_37), &*(Arc::<str>::from("-")));
t_39 = __nm_cat(&*(t_38), &*(Arc::<str>::from("8")));
t_40 = Big::S(13i64);
t_41 = Big::S(3i64);
t_42 = __nm_bofu(((__nm_sblen(&*(x_3.clone()))) as u128));
if (((__nm_blt(t_40.clone(), Big::S(0i64))) | (((__nm_blt(t_41.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), t_40.clone())) | (__nm_blt(__nm_bsub(t_42.clone(), t_40.clone()), t_41.clone())))))))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_43 = (((__nm_btos(t_40.clone())) as u64)).wrapping_add(((__nm_btos(t_41.clone())) as u64));
if ((((((__nm_sbound(&*(x_3.clone()), ((__nm_btos(t_40.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_3.clone()), t_43)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_44 = __nm_sslice(&*(x_3.clone()), ((__nm_btos(t_40)) as u64), ((__nm_btos(t_41)) as u64));
t_45 = __nm_cat(&*(t_39), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from("-")));
t_47 = __nm_cat(&*(t_46), &*(x_25));
t_48 = Big::S(17i64);
t_49 = Big::S(3i64);
t_50 = __nm_bofu(((__nm_sblen(&*(x_3.clone()))) as u128));
if (((__nm_blt(t_48.clone(), Big::S(0i64))) | (((__nm_blt(t_49.clone(), Big::S(0i64))) | (((__nm_blt(t_50.clone(), t_48.clone())) | (__nm_blt(__nm_bsub(t_50.clone(), t_48.clone()), t_49.clone())))))))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_51 = (((__nm_btos(t_48.clone())) as u64)).wrapping_add(((__nm_btos(t_49.clone())) as u64));
if ((((((__nm_sbound(&*(x_3.clone()), ((__nm_btos(t_48.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_3.clone()), t_51)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_52 = __nm_sslice(&*(x_3.clone()), ((__nm_btos(t_48)) as u64), ((__nm_btos(t_49)) as u64));
t_53 = __nm_cat(&*(t_47), &*(t_52));
t_54 = __nm_cat(&*(t_53), &*(Arc::<str>::from("-")));
t_55 = Big::S(20i64);
t_56 = Big::S(12i64);
t_57 = __nm_bofu(((__nm_sblen(&*(x_3.clone()))) as u128));
if (((__nm_blt(t_55.clone(), Big::S(0i64))) | (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), t_55.clone())) | (__nm_blt(__nm_bsub(t_57.clone(), t_55.clone()), t_56.clone())))))))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_58 = (((__nm_btos(t_55.clone())) as u64)).wrapping_add(((__nm_btos(t_56.clone())) as u64));
if ((((((__nm_sbound(&*(x_3.clone()), ((__nm_btos(t_55.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_3.clone()), t_58)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.jobs.derived_uuid", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_59 = __nm_sslice(&*(x_3), ((__nm_btos(t_55)) as u64), ((__nm_btos(t_56)) as u64));
x_60 = __nm_cat(&*(t_54), &*(t_59));
return x_60;
}

pub fn k_strata_storage_api_jobs_exception_expire_45155aac(mut a0: Tstrata_storage_api_jobs_ExceptionRecord) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8> { k_strata_storage_api_jobs_exception_expire_45155aac_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8>>) };
}

pub fn k_strata_storage_api_jobs_exception_expire_45155aac_l_0(mut cp_23: Tstrata_storage_api_jobs_ExceptionRecord, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8> {
return { let __c0 = cp_23; let __c1 = a0; (Arc::new(move |_a0: Tstrata_storage_api_schedules_AutomationRetention| -> u8 { k_strata_storage_api_jobs_exception_expire_45155aac_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8>) };
}

pub fn k_strata_storage_api_jobs_exception_expire_45155aac_l_1(mut cp_2: Tstrata_storage_api_jobs_ExceptionRecord, mut cp_12: Tstrata_types_Timestamp, mut a0: Tstrata_storage_api_schedules_AutomationRetention) -> u8 {
let mut t_3: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_10: i64 = 0i64;
let mut t_11: Big = Big::default();
let mut t_13: i64 = 0i64;
let mut t_14: Big = Big::default();
let mut t_15: i64 = 0i64;
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u8 = 0u8;
t_3 = cp_2.f_1.clone();
t_4 = k_strata_storage_api_jobs_ExceptionKind_se_95efbb07(t_3);
t_5 = cp_2.f_12.clone();
t_6 = ((t_5) ^ (1u8));
t_7 = ((t_4) & (t_6));
t_8 = ((t_7) ^ (1u8));
t_9 = cp_2.f_10.clone();
t_10 = t_9.f_0.clone();
t_11 = __nm_bofs(((t_10) as i128));
t_13 = cp_12.f_0.clone();
t_14 = __nm_bofs(((t_13) as i128));
t_15 = a0.f_2.clone();
t_16 = __nm_bofs(((t_15) as i128));
t_17 = __nm_bsub(t_14, t_16);
t_18 = Big::S(-9223372036854775808i64);
t_19 = k_std_int_max_e3d80f03_u(t_17, t_18);
t_20 = Big::S(9223372036854775807i64);
t_21 = k_std_int_min_dc475d91_u(t_19, t_20);
t_22 = __nm_ble(t_11, t_21);
return ((t_8) & (t_22));
}

pub fn k_strata_storage_api_jobs_exception_expire_45155aac_u(mut a0: Tstrata_storage_api_jobs_ExceptionRecord, mut a1: Tstrata_types_Timestamp, mut a2: Tstrata_storage_api_schedules_AutomationRetention) -> u8 {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_7: i64 = 0i64;
let mut t_8: Big = Big::default();
let mut t_9: i64 = 0i64;
let mut t_10: Big = Big::default();
let mut t_11: i64 = 0i64;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
t_0 = a0.f_1.clone();
t_1 = k_strata_storage_api_jobs_ExceptionKind_se_95efbb07(t_0);
t_2 = a0.f_12.clone();
t_3 = ((t_2) ^ (1u8));
t_4 = ((t_1) & (t_3));
t_5 = ((t_4) ^ (1u8));
t_6 = a0.f_10.clone();
t_7 = t_6.f_0.clone();
t_8 = __nm_bofs(((t_7) as i128));
t_9 = a1.f_0.clone();
t_10 = __nm_bofs(((t_9) as i128));
t_11 = a2.f_2.clone();
t_12 = __nm_bofs(((t_11) as i128));
t_13 = __nm_bsub(t_10, t_12);
t_14 = Big::S(-9223372036854775808i64);
t_15 = k_std_int_max_e3d80f03_u(t_13, t_14);
t_16 = Big::S(9223372036854775807i64);
t_17 = k_std_int_min_dc475d91_u(t_15, t_16);
t_18 = __nm_ble(t_8, t_17);
return ((t_5) & (t_18));
}

pub fn k_strata_storage_api_jobs_job_expired_cff905b9(mut a0: Tstrata_storage_api_jobs_Job) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8> { k_strata_storage_api_jobs_job_expired_cff905b9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8>>) };
}

pub fn k_strata_storage_api_jobs_job_expired_cff905b9_l_0(mut cp_20: Tstrata_storage_api_jobs_Job, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8> {
return { let __c0 = cp_20; let __c1 = a0; (Arc::new(move |_a0: Tstrata_storage_api_schedules_AutomationRetention| -> u8 { k_strata_storage_api_jobs_job_expired_cff905b9_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8>) };
}

pub fn k_strata_storage_api_jobs_job_expired_cff905b9_l_1(mut cp_2: Tstrata_storage_api_jobs_Job, mut cp_9: Tstrata_types_Timestamp, mut a0: Tstrata_storage_api_schedules_AutomationRetention) -> u8 {
let mut t_3: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_7: i64 = 0i64;
let mut t_8: Big = Big::default();
let mut t_10: i64 = 0i64;
let mut t_11: Big = Big::default();
let mut t_12: i64 = 0i64;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_3 = cp_2.f_3.clone();
t_4 = k_strata_storage_api_jobs_JobState_ended_2eb71388(t_3);
t_5 = cp_2.f_11.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_0.clone();
t_8 = __nm_bofs(((t_7) as i128));
t_10 = cp_9.f_0.clone();
t_11 = __nm_bofs(((t_10) as i128));
t_12 = a0.f_0.clone();
t_13 = __nm_bofs(((t_12) as i128));
t_14 = __nm_bsub(t_11, t_13);
t_15 = Big::S(-9223372036854775808i64);
t_16 = k_std_int_max_e3d80f03_u(t_14, t_15);
t_17 = Big::S(9223372036854775807i64);
t_18 = k_std_int_min_dc475d91_u(t_16, t_17);
r_19 = __nm_ble(t_8, t_18);
}
_ => {
__nm_trap();
}
}
}
return ((t_4) & (r_19));
}

pub fn k_strata_storage_api_jobs_job_expired_cff905b9_u(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Tstrata_types_Timestamp, mut a2: Tstrata_storage_api_schedules_AutomationRetention) -> u8 {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_3: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_4: i64 = 0i64;
let mut t_5: Big = Big::default();
let mut t_6: i64 = 0i64;
let mut t_7: Big = Big::default();
let mut t_8: i64 = 0i64;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut r_15: u8 = 0u8;
t_0 = a0.f_3.clone();
t_1 = k_strata_storage_api_jobs_JobState_ended_2eb71388(t_0);
t_2 = a0.f_11.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_0.clone();
t_5 = __nm_bofs(((t_4) as i128));
t_6 = a1.f_0.clone();
t_7 = __nm_bofs(((t_6) as i128));
t_8 = a2.f_0.clone();
t_9 = __nm_bofs(((t_8) as i128));
t_10 = __nm_bsub(t_7, t_9);
t_11 = Big::S(-9223372036854775808i64);
t_12 = k_std_int_max_e3d80f03_u(t_10, t_11);
t_13 = Big::S(9223372036854775807i64);
t_14 = k_std_int_min_dc475d91_u(t_12, t_13);
r_15 = __nm_ble(t_5, t_14);
}
_ => {
__nm_trap();
}
}
}
return ((t_1) & (r_15));
}

pub fn k_strata_storage_api_jobs_job_id_2e93b5ba_u(mut a0: Tstrata_types_TenantId, mut a1: Arc<str>) -> Arc<str> {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_8: Big = Big::default();
let mut t_9: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
t_2 = { let mut __t = t_0; let __v = t_1; __nm_push("strata.storage_api.jobs.job_id", &mut __t, __v); __t };
t_3 = k_std_unicode_encode_7dd1ca56(t_2);
t_4 = __nm_cat(&*(Arc::<str>::from("strata/job/v1")), &*(t_3));
t_5 = a0.f_0.clone();
t_6 = __nm_cat(&*(t_4), &*(t_5));
t_7 = Arc::new(Vec::<Big>::new());
t_8 = Big::S(0i64);
t_9 = { let mut __t = t_7; let __v = t_8; __nm_push("strata.storage_api.jobs.job_id", &mut __t, __v); __t };
t_10 = k_std_unicode_encode_7dd1ca56(t_9);
t_11 = __nm_cat(&*(t_6), &*(t_10));
t_12 = __nm_cat(&*(t_11), &*(a1));
return k_strata_storage_api_jobs_derived_uuid_26abdd79(t_12);
}

pub fn k_strata_storage_api_jobs_job_problem_5bb71361(mut a0: Tstrata_storage_api_jobs_NewJob) -> Tstd_Option_ac72a09a {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_14: u32 = 0u32;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_20: i64 = 0i64;
let mut t_21: u8 = 0u8;
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = __nm_bofu(((__nm_sblen(&*(t_0))) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(x_1.clone(), t_2);
t_4 = k_strata_storage_api_jobs_MAX_JOB_KEY_LEN_b0bd9b12(0u8);
t_5 = __nm_blt(t_4, x_1.clone());
t_6 = ((t_3) | (t_5));
if (t_6) != 0 {
t_7 = k_strata_storage_api_jobs_MAX_JOB_KEY_LEN_b0bd9b12(0u8);
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(&*(Arc::<str>::from("a job key is 1 to ")), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(" bytes, not ")));
t_11 = __nm_bdec(x_1);
t_12 = __nm_cat(&*(t_10), &*(t_11));
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_12)) };
} else {
t_13 = a0.f_3.clone();
t_14 = t_13.f_0.clone();
t_15 = (((t_14) == (0u32)) as u8);
if (t_15) != 0 {
t_16 = a0.f_0.clone();
t_17 = __nm_cat(&*(Arc::<str>::from("job ")), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(": a policy allows at least one attempt")));
r_26 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_18)) };
} else {
t_19 = a0.f_3.clone();
t_20 = t_19.f_3.clone();
t_21 = (((t_20) <= ((0u64 as i64))) as u8);
if (t_21) != 0 {
t_22 = a0.f_0.clone();
t_23 = __nm_cat(&*(Arc::<str>::from("job ")), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from(": a lease lasts a positive time")));
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_24)) };
} else {
r_25 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_26 = r_25;
}
r_27 = r_26;
}
return r_27;
}

pub fn k_strata_storage_api_jobs_leasable_43b77076(mut a0: Tstrata_storage_api_jobs_Job) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> u8 { k_strata_storage_api_jobs_leasable_43b77076_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>) };
}

pub fn k_strata_storage_api_jobs_leasable_43b77076_l_0(mut cp_1: Tstrata_storage_api_jobs_Job, mut a0: Tstrata_types_Timestamp) -> u8 {
let mut t_2: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_3: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_6: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_10: i64 = 0i64;
let mut t_11: Big = Big::default();
let mut t_12: i64 = 0i64;
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
t_2 = cp_1.f_3.clone();
t_3 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_4 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_2, t_3);
t_5 = cp_1.f_3.clone();
t_6 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
t_7 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_5, t_6);
t_8 = ((t_4) | (t_7));
t_9 = cp_1.f_4.clone();
t_10 = t_9.f_0.clone();
t_11 = __nm_bofs(((t_10) as i128));
t_12 = a0.f_0.clone();
t_13 = __nm_bofs(((t_12) as i128));
t_14 = __nm_ble(t_11, t_13);
return ((t_8) & (t_14));
}

pub fn k_strata_storage_api_jobs_leasable_43b77076_u(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Tstrata_types_Timestamp) -> u8 {
let mut t_0: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_1: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_4: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_8: i64 = 0i64;
let mut t_9: Big = Big::default();
let mut t_10: i64 = 0i64;
let mut t_11: Big = Big::default();
let mut t_12: u8 = 0u8;
t_0 = a0.f_3.clone();
t_1 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_2 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_0, t_1);
t_3 = a0.f_3.clone();
t_4 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C1) };
t_5 = k_strata_storage_api_jobs_JobState_eq_af85877f_u(t_3, t_4);
t_6 = ((t_2) | (t_5));
t_7 = a0.f_4.clone();
t_8 = t_7.f_0.clone();
t_9 = __nm_bofs(((t_8) as i128));
t_10 = a1.f_0.clone();
t_11 = __nm_bofs(((t_10) as i128));
t_12 = __nm_ble(t_9, t_11);
return ((t_6) & (t_12));
}

pub fn k_strata_storage_api_jobs_new_job_fb4e8a8e(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_storage_api_jobs_NewJob) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Job>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_storage_api_jobs_NewJob| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Job> { k_strata_storage_api_jobs_new_job_fb4e8a8e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_jobs_NewJob) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Job>>) };
}

pub fn k_strata_storage_api_jobs_new_job_fb4e8a8e_l_0(mut cp_15: Tstrata_types_TenantId, mut a0: Tstrata_storage_api_jobs_NewJob) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Job> {
return { let __c0 = a0; let __c1 = cp_15; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_storage_api_jobs_Job { k_strata_storage_api_jobs_new_job_fb4e8a8e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Job>) };
}

pub fn k_strata_storage_api_jobs_new_job_fb4e8a8e_l_1(mut cp_2: Tstrata_storage_api_jobs_NewJob, mut cp_3: Tstrata_types_TenantId, mut a0: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Job {
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_8: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_10: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_13: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_4 = cp_2.f_0.clone();
t_5 = k_strata_storage_api_jobs_job_id_2e93b5ba_u(cp_3, t_4);
t_6 = cp_2.f_0.clone();
t_7 = cp_2.f_1.clone();
t_8 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_9 = cp_2.f_2.clone();
t_10 = cp_2.f_3.clone();
t_11 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_12 = Arc::new(Vec::<Arc<str>>::new());
t_13 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
t_14 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_storage_api_jobs_Job { f_0: t_5, f_1: t_6, f_2: t_7, f_3: t_8, f_4: t_9, f_5: a0, f_6: 0u32, f_7: t_10, f_8: 0u64, f_9: t_11, f_10: t_12, f_11: t_13, f_12: t_14, f_13: 0u64 };
}

pub fn k_strata_storage_api_jobs_new_job_fb4e8a8e_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_storage_api_jobs_NewJob, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_Job {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_4: Tstrata_storage_api_jobs_JobState = Tstrata_storage_api_jobs_JobState::__nm_zero();
let mut t_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_6: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_8: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_9: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = k_strata_storage_api_jobs_job_id_2e93b5ba_u(a0, t_0);
t_2 = a1.f_0.clone();
t_3 = a1.f_1.clone();
t_4 = Tstrata_storage_api_jobs_JobState { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobState::C0) };
t_5 = a1.f_2.clone();
t_6 = a1.f_3.clone();
t_7 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_8 = Arc::new(Vec::<Arc<str>>::new());
t_9 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
t_10 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_storage_api_jobs_Job { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_5, f_5: a2, f_6: 0u32, f_7: t_6, f_8: 0u64, f_9: t_7, f_10: t_8, f_11: t_9, f_12: t_10, f_13: 0u64 };
}

pub fn k_strata_storage_api_jobs_report_fails_job_e7dd9474(mut a0: Tstrata_storage_api_jobs_Job) -> Arc<dyn Fn(Tstrata_storage_api_jobs_JobReport) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_storage_api_jobs_JobReport| -> u8 { k_strata_storage_api_jobs_report_fails_job_e7dd9474_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_jobs_JobReport) -> u8>) };
}

pub fn k_strata_storage_api_jobs_report_fails_job_e7dd9474_l_0(mut cp_3: Tstrata_storage_api_jobs_Job, mut a0: Tstrata_storage_api_jobs_JobReport) -> u8 {
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_6: u32 = 0u32;
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_10: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_JobReport::C0 => {
r_10 = 0u8;
}
__nm_Tstrata_storage_api_jobs_JobReport::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
t_4 = ((v_2) ^ (1u8));
t_5 = cp_3.f_7.clone();
t_6 = t_5.f_0.clone();
t_7 = cp_3.f_6.clone();
t_8 = (((t_6) <= (t_7)) as u8);
r_10 = ((t_4) | (t_8));
}
__nm_Tstrata_storage_api_jobs_JobReport::C2(__f0) => {
v_9 = __f0.clone();
r_10 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_storage_api_jobs_report_fails_job_e7dd9474_u(mut a0: Tstrata_storage_api_jobs_Job, mut a1: Tstrata_storage_api_jobs_JobReport) -> u8 {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_4: u32 = 0u32;
let mut t_5: u32 = 0u32;
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_8: u8 = 0u8;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_storage_api_jobs_JobReport::C0 => {
r_8 = 0u8;
}
__nm_Tstrata_storage_api_jobs_JobReport::C1(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = ((v_1) ^ (1u8));
t_3 = a0.f_7.clone();
t_4 = t_3.f_0.clone();
t_5 = a0.f_6.clone();
t_6 = (((t_4) <= (t_5)) as u8);
r_8 = ((t_2) | (t_6));
}
__nm_Tstrata_storage_api_jobs_JobReport::C2(__f0) => {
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

pub fn k_strata_storage_api_jobs_retry_delay_ms_a79e0e96(mut a0: Tstrata_storage_api_jobs_RetryPolicy) -> Arc<dyn Fn(u32) -> i64> {
return { let __c0 = a0; (Arc::new(move |_a0: u32| -> i64 { k_strata_storage_api_jobs_retry_delay_ms_a79e0e96_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u32) -> i64>) };
}

pub fn k_strata_storage_api_jobs_retry_delay_ms_a79e0e96_l_0(mut cp_1: Tstrata_storage_api_jobs_RetryPolicy, mut a0: u32) -> i64 {
let mut t_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: i64 = 0i64;
let mut t_7: Big = Big::default();
let mut x_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut x_17: Big = Big::default();
let mut x_18: Big = Big::default();
t_2 = cp_1.f_1.clone();
t_3 = __nm_bofs(((t_2) as i128));
t_4 = Big::S(0i64);
x_5 = k_std_int_max_e3d80f03_u(t_3, t_4);
t_6 = cp_1.f_2.clone();
t_7 = __nm_bofs(((t_6) as i128));
x_8 = k_std_int_max_e3d80f03_u(t_7, x_5.clone());
t_9 = __nm_bofu(((a0) as u128));
t_10 = Big::S(1i64);
t_11 = __nm_bsub(t_9, t_10);
t_12 = Big::S(0i64);
t_13 = k_std_int_max_e3d80f03_u(t_11, t_12);
t_14 = Big::S(40i64);
x_15 = k_std_int_min_dc475d91_u(t_13, t_14);
x_16 = k_std_int_pow2_817abaa9(x_15);
x_17 = __nm_bmul(x_5, x_16);
x_18 = k_std_int_min_dc475d91_u(x_17, x_8);
if (((__nm_blt(x_18.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_18.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.retry_delay_ms", &*(Arc::<str>::from("i64 out of range")));
} else {
}
return ((__nm_btos(x_18)) as i64);
}

pub fn k_strata_storage_api_jobs_retry_delay_ms_a79e0e96_u(mut a0: Tstrata_storage_api_jobs_RetryPolicy, mut a1: u32) -> i64 {
let mut t_0: i64 = 0i64;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut x_3: Big = Big::default();
let mut t_4: i64 = 0i64;
let mut t_5: Big = Big::default();
let mut x_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut x_13: Big = Big::default();
let mut x_14: Big = Big::default();
let mut x_15: Big = Big::default();
let mut x_16: Big = Big::default();
t_0 = a0.f_1.clone();
t_1 = __nm_bofs(((t_0) as i128));
t_2 = Big::S(0i64);
x_3 = k_std_int_max_e3d80f03_u(t_1, t_2);
t_4 = a0.f_2.clone();
t_5 = __nm_bofs(((t_4) as i128));
x_6 = k_std_int_max_e3d80f03_u(t_5, x_3.clone());
t_7 = __nm_bofu(((a1) as u128));
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = Big::S(0i64);
t_11 = k_std_int_max_e3d80f03_u(t_9, t_10);
t_12 = Big::S(40i64);
x_13 = k_std_int_min_dc475d91_u(t_11, t_12);
x_14 = k_std_int_pow2_817abaa9(x_13);
x_15 = __nm_bmul(x_3, x_14);
x_16 = k_std_int_min_dc475d91_u(x_15, x_6);
if (((__nm_blt(x_16.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_16.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.retry_delay_ms", &*(Arc::<str>::from("i64 out of range")));
} else {
}
return ((__nm_btos(x_16)) as i64);
}

pub fn k_strata_storage_api_jobs_run_expired_2fb4720c(mut a0: Tstrata_storage_api_jobs_RunRecord) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8> { k_strata_storage_api_jobs_run_expired_2fb4720c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8>>) };
}

pub fn k_strata_storage_api_jobs_run_expired_2fb4720c_l_0(mut cp_20: Tstrata_storage_api_jobs_RunRecord, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8> {
return { let __c0 = cp_20; let __c1 = a0; (Arc::new(move |_a0: Tstrata_storage_api_schedules_AutomationRetention| -> u8 { k_strata_storage_api_jobs_run_expired_2fb4720c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_schedules_AutomationRetention) -> u8>) };
}

pub fn k_strata_storage_api_jobs_run_expired_2fb4720c_l_1(mut cp_2: Tstrata_storage_api_jobs_RunRecord, mut cp_9: Tstrata_types_Timestamp, mut a0: Tstrata_storage_api_schedules_AutomationRetention) -> u8 {
let mut t_3: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_7: i64 = 0i64;
let mut t_8: Big = Big::default();
let mut t_10: i64 = 0i64;
let mut t_11: Big = Big::default();
let mut t_12: i64 = 0i64;
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut r_19: u8 = 0u8;
t_3 = cp_2.f_4.clone();
t_4 = k_strata_storage_api_jobs_RunState_ended_11cdc029(t_3);
t_5 = cp_2.f_13.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_0.clone();
t_8 = __nm_bofs(((t_7) as i128));
t_10 = cp_9.f_0.clone();
t_11 = __nm_bofs(((t_10) as i128));
t_12 = a0.f_1.clone();
t_13 = __nm_bofs(((t_12) as i128));
t_14 = __nm_bsub(t_11, t_13);
t_15 = Big::S(-9223372036854775808i64);
t_16 = k_std_int_max_e3d80f03_u(t_14, t_15);
t_17 = Big::S(9223372036854775807i64);
t_18 = k_std_int_min_dc475d91_u(t_16, t_17);
r_19 = __nm_ble(t_8, t_18);
}
_ => {
__nm_trap();
}
}
}
return ((t_4) & (r_19));
}

pub fn k_strata_storage_api_jobs_run_expired_2fb4720c_u(mut a0: Tstrata_storage_api_jobs_RunRecord, mut a1: Tstrata_types_Timestamp, mut a2: Tstrata_storage_api_schedules_AutomationRetention) -> u8 {
let mut t_0: Tstrata_storage_api_jobs_RunState = Tstrata_storage_api_jobs_RunState::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_3: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_4: i64 = 0i64;
let mut t_5: Big = Big::default();
let mut t_6: i64 = 0i64;
let mut t_7: Big = Big::default();
let mut t_8: i64 = 0i64;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut r_15: u8 = 0u8;
t_0 = a0.f_4.clone();
t_1 = k_strata_storage_api_jobs_RunState_ended_11cdc029(t_0);
t_2 = a0.f_13.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_0.clone();
t_5 = __nm_bofs(((t_4) as i128));
t_6 = a1.f_0.clone();
t_7 = __nm_bofs(((t_6) as i128));
t_8 = a2.f_1.clone();
t_9 = __nm_bofs(((t_8) as i128));
t_10 = __nm_bsub(t_7, t_9);
t_11 = Big::S(-9223372036854775808i64);
t_12 = k_std_int_max_e3d80f03_u(t_10, t_11);
t_13 = Big::S(9223372036854775807i64);
t_14 = k_std_int_min_dc475d91_u(t_12, t_13);
r_15 = __nm_ble(t_5, t_14);
}
_ => {
__nm_trap();
}
}
}
return ((t_1) & (r_15));
}

pub fn k_strata_storage_api_jobs_settle_problem_9ce2732a(mut a0: Tstrata_storage_api_jobs_ExceptionRecord) -> Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> Tstd_Option_ac72a09a { k_strata_storage_api_jobs_settle_problem_9ce2732a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_storage_api_jobs_settle_problem_9ce2732a_l_0(mut cp_1: Tstrata_storage_api_jobs_ExceptionRecord, mut a0: u8) -> Tstd_Option_ac72a09a {
let mut t_2: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_11: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut t_14: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut r_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut r_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_20: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_21: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_2 = cp_1.f_1.clone();
t_3 = k_strata_storage_api_jobs_ExceptionKind_se_95efbb07(t_2);
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
t_5 = cp_1.f_1.clone();
t_6 = k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1(t_5);
t_7 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(" record is settled when it is written")));
r_21 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_8)) };
} else {
t_9 = cp_1.f_12.clone();
if (t_9) != 0 {
r_20 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the record is settled already"))) };
} else {
t_10 = cp_1.f_1.clone();
t_11 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C2) };
t_12 = k_strata_storage_api_jobs_ExceptionKind_eq_1020b315_u(t_10, t_11);
t_13 = ((a0) & (t_12));
if (t_13) != 0 {
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("releasing a parked event is not built"))) };
} else {
t_14 = cp_1.f_8.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_16 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_15 = __f0.clone();
r_16 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_17 = ((a0) & (r_16));
if (t_17) != 0 {
r_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the record names no job to release"))) };
} else {
r_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_19 = r_18;
}
r_20 = r_19;
}
r_21 = r_20;
}
return r_21;
}

pub fn k_strata_storage_api_jobs_settle_problem_9ce2732a_u(mut a0: Tstrata_storage_api_jobs_ExceptionRecord, mut a1: u8) -> Tstd_Option_ac72a09a {
let mut t_0: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_1: u8 = 0u8;
let mut t_2: u8 = 0u8;
let mut t_3: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: u8 = 0u8;
let mut t_8: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_9: Tstrata_storage_api_jobs_ExceptionKind = Tstrata_storage_api_jobs_ExceptionKind::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut r_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = k_strata_storage_api_jobs_ExceptionKind_se_95efbb07(t_0);
t_2 = ((t_1) ^ (1u8));
if (t_2) != 0 {
t_3 = a0.f_1.clone();
t_4 = k_strata_storage_api_jobs_ExceptionKind_as_8ce582e1(t_3);
t_5 = __nm_cat(&*(Arc::<str>::from("a ")), &*(t_4));
t_6 = __nm_cat(&*(t_5), &*(Arc::<str>::from(" record is settled when it is written")));
r_19 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_6)) };
} else {
t_7 = a0.f_12.clone();
if (t_7) != 0 {
r_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the record is settled already"))) };
} else {
t_8 = a0.f_1.clone();
t_9 = Tstrata_storage_api_jobs_ExceptionKind { v: Arc::new(__nm_Tstrata_storage_api_jobs_ExceptionKind::C2) };
t_10 = k_strata_storage_api_jobs_ExceptionKind_eq_1020b315_u(t_8, t_9);
t_11 = ((a1) & (t_10));
if (t_11) != 0 {
r_17 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("releasing a parked event is not built"))) };
} else {
t_12 = a0.f_8.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_15 = ((a1) & (r_14));
if (t_15) != 0 {
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the record names no job to release"))) };
} else {
r_16 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_17 = r_16;
}
r_18 = r_17;
}
r_19 = r_18;
}
return r_19;
}

pub fn k_strata_storage_api_jobs_start_job_7e1fb61c_u(mut a0: Tstrata_types_AutomationStart, mut a1: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
let mut t_0: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_13: Tstd_Option_c283ed13 = Tstd_Option_c283ed13::__nm_zero();
let mut t_14: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_17: u32 = 0u32;
let mut t_18: Big = Big::default();
let mut t_19: u64 = 0u64;
let mut t_20: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_22: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_23: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_24: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_25: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut t_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_27: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_28: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_0.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("start:")), &*(t_1));
t_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(":")));
t_4 = a0.f_1.clone();
t_5 = t_4.f_0.clone();
t_6 = __nm_cat(&*(t_3), &*(t_5));
t_7 = __nm_cat(&*(t_6), &*(Arc::<str>::from(":")));
t_8 = a0.f_2.clone();
t_9 = __nm_bofu(((t_8) as u128));
t_10 = __nm_bdec(t_9);
t_11 = __nm_cat(&*(t_7), &*(t_10));
t_12 = a0.f_0.clone();
t_13 = Tstd_Option_c283ed13 { v: Arc::new(__nm_Tstd_Option_c283ed13::C1(t_12)) };
t_14 = a0.f_1.clone();
t_15 = a0.f_2.clone();
t_16 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_15)) };
t_17 = a0.f_3.clone();
t_18 = __nm_bofu(((t_17) as u128));
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_18.clone())))) != 0 {
__nm_fail("strata.storage_api.jobs.start_job", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_19 = ((__nm_btos(t_18)) as u64);
t_20 = a0.f_8.clone();
t_21 = a0.f_4.clone();
t_22 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_21)) };
t_23 = a0.f_5.clone();
t_24 = a0.f_6.clone();
t_25 = Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C1(t_24)) };
t_26 = a0.f_7.clone();
t_27 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C0(t_13, t_14, t_16, t_19, t_20, t_22, t_23, t_25, t_26)) };
t_28 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
return Tstrata_storage_api_jobs_NewJob { f_0: t_11, f_1: t_27, f_2: a1, f_3: t_28 };
}

pub fn k_strata_storage_api_jobs_trigger_intake_01072c8e(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TransitionResult) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_84c4f15d>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TransitionResult| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_84c4f15d> { k_strata_storage_api_jobs_trigger_intake_01072c8e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TransitionResult) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_84c4f15d>>) };
}

pub fn k_strata_storage_api_jobs_trigger_intake_01072c8e_l_0(mut cp_30: Tstrata_types_TenantId, mut a0: Tstrata_types_TransitionResult) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_84c4f15d> {
return { let __c0 = a0; let __c1 = cp_30; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_84c4f15d { k_strata_storage_api_jobs_trigger_intake_01072c8e_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_84c4f15d>) };
}

pub fn k_strata_storage_api_jobs_trigger_intake_01072c8e_l_1(mut cp_2: Tstrata_types_TransitionResult, mut cp_27: Tstrata_types_TenantId, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_84c4f15d {
let mut t_3: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_6: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: u64 = 0u64;
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_13: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut v_14: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut r_15: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut v_23: u64 = 0u64;
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut v_26: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_28: Tstrata_storage_api_jobs_ExceptionRecord = Tstrata_storage_api_jobs_ExceptionRecord::__nm_zero();
let mut r_29: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>> = Arc::new(Vec::new());
t_3 = cp_2.f_2.clone();
t_4 = Arc::new(Vec::<Tstrata_storage_api_jobs_NewJob>::new());
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.storage_api.jobs.trigger_intake");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_types_Effect::C0(__f0) => {
v_10 = __f0.clone();
r_15 = t_5;
}
__nm_Tstrata_types_Effect::C1(__f0) => {
v_11 = __f0.clone();
r_15 = t_5;
}
__nm_Tstrata_types_Effect::C2(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_storage_api_jobs_start_job_7e1fb61c_u(v_12, a0.clone());
r_15 = { let mut __t = t_5; let __v = t_13; __nm_push("strata.storage_api.jobs.trigger_intake", &mut __t, __v); __t };
}
__nm_Tstrata_types_Effect::C3(__f0) => {
v_14 = __f0.clone();
r_15 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_15;
t_7 = (t_7).wrapping_add(1u64);
}
t_16 = cp_2.f_2.clone();
t_17 = Arc::new(Vec::<Tstrata_storage_api_jobs_ExceptionRecord>::new());
t_18 = t_17;
t_20 = 0u64;
t_21 = (t_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.storage_api.jobs.trigger_intake");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_16[__nm_ix(t_20)].clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstrata_types_Effect::C0(__f0) => {
v_23 = __f0.clone();
r_29 = t_18;
}
__nm_Tstrata_types_Effect::C1(__f0) => {
v_24 = __f0.clone();
r_29 = t_18;
}
__nm_Tstrata_types_Effect::C2(__f0) => {
v_25 = __f0.clone();
r_29 = t_18;
}
__nm_Tstrata_types_Effect::C3(__f0) => {
v_26 = __f0.clone();
t_28 = k_strata_storage_api_jobs_declined_record_5e011a9b_u(cp_27.clone(), v_26, a0.clone());
r_29 = { let mut __t = t_18; let __v = t_28; __nm_push("strata.storage_api.jobs.trigger_intake", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_18 = r_29;
t_20 = (t_20).wrapping_add(1u64);
}
return Tstd_Tuple2_84c4f15d { f_0: t_5, f_1: t_18 };
}

pub fn k_strata_storage_api_jobs_trigger_intake_01072c8e_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_TransitionResult, mut a2: Tstrata_types_Timestamp) -> Tstd_Tuple2_84c4f15d {
let mut t_0: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: u64 = 0u64;
let mut v_8: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_9: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_10: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut v_11: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut r_12: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_Effect>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut v_20: u64 = 0u64;
let mut v_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_22: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut v_23: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_24: Tstrata_storage_api_jobs_ExceptionRecord = Tstrata_storage_api_jobs_ExceptionRecord::__nm_zero();
let mut r_25: Arc<Vec<Tstrata_storage_api_jobs_ExceptionRecord>> = Arc::new(Vec::new());
t_0 = a1.f_2.clone();
t_1 = Arc::new(Vec::<Tstrata_storage_api_jobs_NewJob>::new());
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.storage_api.jobs.trigger_intake");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Effect::C0(__f0) => {
v_7 = __f0.clone();
r_12 = t_2;
}
__nm_Tstrata_types_Effect::C1(__f0) => {
v_8 = __f0.clone();
r_12 = t_2;
}
__nm_Tstrata_types_Effect::C2(__f0) => {
v_9 = __f0.clone();
t_10 = k_strata_storage_api_jobs_start_job_7e1fb61c_u(v_9, a2.clone());
r_12 = { let mut __t = t_2; let __v = t_10; __nm_push("strata.storage_api.jobs.trigger_intake", &mut __t, __v); __t };
}
__nm_Tstrata_types_Effect::C3(__f0) => {
v_11 = __f0.clone();
r_12 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_12;
t_4 = (t_4).wrapping_add(1u64);
}
t_13 = a1.f_2.clone();
t_14 = Arc::new(Vec::<Tstrata_storage_api_jobs_ExceptionRecord>::new());
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.storage_api.jobs.trigger_intake");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Effect::C0(__f0) => {
v_20 = __f0.clone();
r_25 = t_15;
}
__nm_Tstrata_types_Effect::C1(__f0) => {
v_21 = __f0.clone();
r_25 = t_15;
}
__nm_Tstrata_types_Effect::C2(__f0) => {
v_22 = __f0.clone();
r_25 = t_15;
}
__nm_Tstrata_types_Effect::C3(__f0) => {
v_23 = __f0.clone();
t_24 = k_strata_storage_api_jobs_declined_record_5e011a9b_u(a0.clone(), v_23, a2.clone());
r_25 = { let mut __t = t_15; let __v = t_24; __nm_push("strata.storage_api.jobs.trigger_intake", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_25;
t_17 = (t_17).wrapping_add(1u64);
}
return Tstd_Tuple2_84c4f15d { f_0: t_2, f_1: t_15 };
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

pub fn k_strata_storage_api_ledger_audit_EXPIRY_4a167cd9(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger.expiry");
}

pub fn k_strata_storage_api_ledger_audit_KIND_24e505f9(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("audit");
}

pub fn k_strata_storage_api_ledger_audit_POSTING_97d97c99(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger.posting");
}

pub fn k_strata_storage_api_ledger_audit_REVERSAL_25c83b4b(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger.reversal");
}

pub fn k_strata_storage_api_ledger_audit_VERIFICA_35fba551(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("ledger.verification");
}

pub fn k_strata_storage_api_ledger_audit_header_o_6fde9a10_u(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context) -> Tstrata_storage_api_ledger_audit_Header {
let mut v_0: Arc<str> = Arc::<str>::from("");
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_2: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_7: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_8: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_9: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_14: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_15: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_18: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_23: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_26: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_27: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_28: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_29: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_33: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_39: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_40: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_41: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_44: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_45: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_46: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_47: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_51: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_52: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_53: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_56: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_57: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_62: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_63: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut v_65: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_66: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_69: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_70: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_71: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_74: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_75: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut t_76: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_79: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_81: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_82: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_85: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_86: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_87: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_88: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_89: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_90: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_93: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_95: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_96: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_97: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_100: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_101: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_102: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_103: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_104: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_105: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_106: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_109: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_110: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_111: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_112: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_113: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_114: u64 = 0u64;
let mut t_115: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_118: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_119: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_120: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Arc<str> = Arc::<str>::from("");
let mut t_123: Arc<str> = Arc::<str>::from("");
let mut t_124: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_125: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_126: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_127: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_128: Arc<str> = Arc::<str>::from("");
let mut t_129: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_130: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_131: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_132: Arc<str> = Arc::<str>::from("");
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_135: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_136: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut r_138: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_139: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_140: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_141: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_142: Arc<str> = Arc::<str>::from("");
let mut t_143: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_144: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_145: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_146: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_147: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_150: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_151: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_152: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_153: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_154: Arc<str> = Arc::<str>::from("");
let mut t_155: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_156: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_157: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_158: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_159: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_160: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_163: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_164: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_165: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_166: u64 = 0u64;
let mut v_167: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_168: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_171: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_172: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_173: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_174: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_175: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_178: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_179: Tstrata_storage_api_ledger_audit_Header = Tstrata_storage_api_ledger_audit_Header::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C0(v_0, v_1)) };
t_3 = k_strata_kernel_intent_Intent_name_5451fcbd(t_2);
t_4 = a1.f_6.clone();
t_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_3, f_1: t_4, f_2: t_5 };
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
t_9 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C1(v_6, v_7, v_8)) };
t_10 = k_strata_kernel_intent_Intent_name_5451fcbd(t_9);
t_11 = a1.f_6.clone();
t_12 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_10, f_1: t_11, f_2: t_12 };
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
t_15 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C2(v_13, v_14)) };
t_16 = k_strata_kernel_intent_Intent_name_5451fcbd(t_15);
t_17 = a1.f_6.clone();
t_18 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_16, f_1: t_17, f_2: t_18 };
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
v_21 = __f2.clone();
v_22 = __f3.clone();
t_23 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C3(v_19, v_20, v_21, v_22)) };
t_24 = k_strata_kernel_intent_Intent_name_5451fcbd(t_23);
t_25 = a1.f_6.clone();
t_26 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_24, f_1: t_25, f_2: t_26 };
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
t_29 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C4(v_27, v_28)) };
t_30 = k_strata_kernel_intent_Intent_name_5451fcbd(t_29);
t_31 = a1.f_6.clone();
t_32 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_30, f_1: t_31, f_2: t_32 };
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_33 = __f0.clone();
v_34 = __f1.clone();
t_35 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C5(v_33, v_34)) };
t_36 = k_strata_kernel_intent_Intent_name_5451fcbd(t_35);
t_37 = a1.f_6.clone();
t_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_36, f_1: t_37, f_2: t_38 };
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
t_41 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C6(v_39, v_40)) };
t_42 = k_strata_kernel_intent_Intent_name_5451fcbd(t_41);
t_43 = a1.f_6.clone();
t_44 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_42, f_1: t_43, f_2: t_44 };
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_45 = __f0.clone();
v_46 = __f1.clone();
t_47 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C7(v_45, v_46)) };
t_48 = k_strata_kernel_intent_Intent_name_5451fcbd(t_47);
t_49 = a1.f_6.clone();
t_50 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_48, f_1: t_49, f_2: t_50 };
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_51 = __f0.clone();
v_52 = __f1.clone();
t_53 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C8(v_51, v_52)) };
t_54 = k_strata_kernel_intent_Intent_name_5451fcbd(t_53);
t_55 = a1.f_6.clone();
t_56 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_54, f_1: t_55, f_2: t_56 };
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_57 = __f0.clone();
v_58 = __f1.clone();
t_59 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C9(v_57, v_58)) };
t_60 = k_strata_kernel_intent_Intent_name_5451fcbd(t_59);
t_61 = a1.f_6.clone();
t_62 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_60, f_1: t_61, f_2: t_62 };
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_63 = __f0.clone();
v_64 = __f1.clone();
v_65 = __f2.clone();
t_66 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C10(v_63, v_64, v_65)) };
t_67 = k_strata_kernel_intent_Intent_name_5451fcbd(t_66);
t_68 = a1.f_6.clone();
t_69 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_67, f_1: t_68, f_2: t_69 };
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_70 = __f0.clone();
t_71 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C11(v_70)) };
t_72 = k_strata_kernel_intent_Intent_name_5451fcbd(t_71);
t_73 = a1.f_6.clone();
t_74 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_72, f_1: t_73, f_2: t_74 };
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_75 = __f0.clone();
t_76 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C12(v_75)) };
t_77 = k_strata_kernel_intent_Intent_name_5451fcbd(t_76);
t_78 = a1.f_6.clone();
t_79 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_77, f_1: t_78, f_2: t_79 };
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
t_82 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C13(v_80, v_81)) };
t_83 = k_strata_kernel_intent_Intent_name_5451fcbd(t_82);
t_84 = a1.f_6.clone();
t_85 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_83, f_1: t_84, f_2: t_85 };
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
v_88 = __f2.clone();
v_89 = __f3.clone();
t_90 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C14(v_86, v_87, v_88, v_89)) };
t_91 = k_strata_kernel_intent_Intent_name_5451fcbd(t_90);
t_92 = a1.f_6.clone();
t_93 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_91, f_1: t_92, f_2: t_93 };
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_94 = __f0.clone();
v_95 = __f1.clone();
v_96 = __f2.clone();
t_97 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C15(v_94, v_95, v_96)) };
t_98 = k_strata_kernel_intent_Intent_name_5451fcbd(t_97);
t_99 = a1.f_6.clone();
t_100 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_98, f_1: t_99, f_2: t_100 };
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_101 = __f0.clone();
v_102 = __f1.clone();
v_103 = __f2.clone();
v_104 = __f3.clone();
v_105 = __f4.clone();
t_106 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C16(v_101, v_102, v_103, v_104, v_105)) };
t_107 = k_strata_kernel_intent_Intent_name_5451fcbd(t_106);
t_108 = a1.f_6.clone();
t_109 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_107, f_1: t_108, f_2: t_109 };
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_110 = __f0.clone();
v_111 = __f1.clone();
v_112 = __f2.clone();
v_113 = __f3.clone();
v_114 = __f4.clone();
t_115 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C17(v_110, v_111, v_112, v_113, v_114)) };
t_116 = k_strata_kernel_intent_Intent_name_5451fcbd(t_115);
t_117 = a1.f_6.clone();
t_118 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_116, f_1: t_117, f_2: t_118 };
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_119 = __f0.clone();
v_120 = __f1.clone();
v_121 = __f2.clone();
t_122 = v_119.f_0.clone();
t_123 = __nm_cat(&*(Arc::<str>::from("operation:")), &*(t_122));
t_124 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_121)) };
t_125 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_123, f_1: t_124, f_2: t_125 };
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_126 = __f0.clone();
t_127 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C19(v_126)) };
t_128 = k_strata_kernel_intent_Intent_name_5451fcbd(t_127);
t_129 = a1.f_6.clone();
t_130 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_128, f_1: t_129, f_2: t_130 };
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_131 = __f0.clone();
t_132 = v_131.f_0.clone();
t_133 = v_131.f_1.clone();
t_134 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_133)) };
t_135 = v_131.f_3.clone();
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_138 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_136 = __f0.clone();
t_137 = v_136.f_0.clone();
r_138 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_137)) };
}
_ => {
__nm_trap();
}
}
}
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_132, f_1: t_134, f_2: r_138 };
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_139 = __f0.clone();
v_140 = __f1.clone();
t_141 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C21(v_139, v_140)) };
t_142 = k_strata_kernel_intent_Intent_name_5451fcbd(t_141);
t_143 = a1.f_6.clone();
t_144 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_142, f_1: t_143, f_2: t_144 };
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_145 = __f0.clone();
v_146 = __f1.clone();
t_147 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C22(v_145, v_146)) };
t_148 = k_strata_kernel_intent_Intent_name_5451fcbd(t_147);
t_149 = a1.f_6.clone();
t_150 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_148, f_1: t_149, f_2: t_150 };
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_151 = __f0.clone();
v_152 = __f1.clone();
t_153 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C23(v_151, v_152)) };
t_154 = k_strata_kernel_intent_Intent_name_5451fcbd(t_153);
t_155 = a1.f_6.clone();
t_156 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_154, f_1: t_155, f_2: t_156 };
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_157 = __f0.clone();
v_158 = __f1.clone();
v_159 = __f2.clone();
t_160 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C24(v_157, v_158, v_159)) };
t_161 = k_strata_kernel_intent_Intent_name_5451fcbd(t_160);
t_162 = a1.f_6.clone();
t_163 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_161, f_1: t_162, f_2: t_163 };
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_164 = __f0.clone();
v_165 = __f1.clone();
v_166 = __f2.clone();
v_167 = __f3.clone();
t_168 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C25(v_164, v_165, v_166, v_167)) };
t_169 = k_strata_kernel_intent_Intent_name_5451fcbd(t_168);
t_170 = a1.f_6.clone();
t_171 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_169, f_1: t_170, f_2: t_171 };
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_172 = __f0.clone();
v_173 = __f1.clone();
v_174 = __f2.clone();
t_175 = Tstrata_types_Intent { v: Arc::new(__nm_Tstrata_types_Intent::C26(v_172, v_173, v_174)) };
t_176 = k_strata_kernel_intent_Intent_name_5451fcbd(t_175);
t_177 = a1.f_6.clone();
t_178 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
r_179 = Tstrata_storage_api_ledger_audit_Header { f_0: t_176, f_1: t_177, f_2: t_178 };
}
_ => {
__nm_trap();
}
}
}
return r_179;
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f(mut a0: Tstrata_types_Intent) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_types_StateDelta) -> Arc<Vec<Tstrata_storage_api_AuditEntry>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(Tstrata_types_StateDelta) -> Arc<Vec<Tstrata_storage_api_AuditEntry>>> { k_strata_storage_api_ledger_audit_lines_5f5a750f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_types_StateDelta) -> Arc<Vec<Tstrata_storage_api_AuditEntry>>>>) };
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_l_0(mut cp_242: Tstrata_types_Intent, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(Tstrata_types_StateDelta) -> Arc<Vec<Tstrata_storage_api_AuditEntry>>> {
return { let __c0 = cp_242; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_StateDelta| -> Arc<Vec<Tstrata_storage_api_AuditEntry>> { k_strata_storage_api_ledger_audit_lines_5f5a750f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_StateDelta) -> Arc<Vec<Tstrata_storage_api_AuditEntry>>>) };
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_l_1(mut cp_2: Tstrata_types_Intent, mut cp_3: Tstrata_types_Context, mut a0: Tstrata_types_StateDelta) -> Arc<Vec<Tstrata_storage_api_AuditEntry>> {
let mut x_4: Tstrata_storage_api_ledger_audit_Header = Tstrata_storage_api_ledger_audit_Header::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut v_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_15: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_17: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_18: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_19: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_21: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut v_23: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_24: u64 = 0u64;
let mut v_25: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_26: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut v_27: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut v_28: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_29: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_30: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_31: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_32: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut v_33: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_34: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_35: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut t_38: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_46: Tstd_Tuple2_cf6f43bf = Tstd_Tuple2_cf6f43bf::__nm_zero();
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut t_48: u8 = 0u8;
let mut t_49: Tstd_Tuple2_cf6f43bf = Tstd_Tuple2_cf6f43bf::__nm_zero();
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_54: Arc<str> = Arc::<str>::from("");
let mut r_55: u8 = 0u8;
let mut x_56: u8 = 0u8;
let mut t_67: Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstd_Tuple2_cf6f43bf> = (Arc::new(|_p0: Tstd_Tuple2_cf6f43bf| -> Tstd_Tuple2_cf6f43bf { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstd_Tuple2_cf6f43bf>);
let mut t_68: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_73: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_74: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_75: Tstd_Tuple2_cf6f43bf = Tstd_Tuple2_cf6f43bf::__nm_zero();
let mut r_76: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut r_77: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut t_237: Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstrata_storage_api_AuditEntry> = (Arc::new(|_p0: Tstd_Tuple2_cf6f43bf| -> Tstrata_storage_api_AuditEntry { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstrata_storage_api_AuditEntry>);
let mut t_238: Arc<Vec<Tstrata_storage_api_AuditEntry>> = Arc::new(Vec::new());
let mut t_239: u64 = 0u64;
let mut t_240: u64 = 0u64;
x_4 = k_strata_storage_api_ledger_audit_header_o_6fde9a10_u(cp_2, cp_3.clone());
t_5 = a0.f_5.clone();
t_6 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_12 = __f0.clone();
r_34 = t_7;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_13 = __f0.clone();
r_34 = t_7;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_34 = t_7;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_16 = __f0.clone();
r_34 = t_7;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_34 = t_7;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_19 = __f0.clone();
r_34 = t_7;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
v_22 = __f2.clone();
r_34 = t_7;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_34 = t_7;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_25 = __f0.clone();
{ let __nm_s = v_25;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_26 = __f0.clone();
r_32 = t_7;
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_27 = __f0.clone();
r_32 = { let mut __t = t_7; let __v = v_27; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_28 = __f0.clone();
r_32 = t_7;
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
v_31 = __f2.clone();
r_32 = t_7;
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_33 = __f0.clone();
r_34 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_34;
t_9 = (t_9).wrapping_add(1u64);
}
x_35 = t_7;
t_36 = Arc::new(Vec::<Tstd_Tuple2_cf6f43bf>::new());
t_37 = t_36;
t_39 = 0u64;
t_40 = (x_35.len() as u64);
'l_L_41: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = x_35[__nm_ix(t_39)].clone();
t_42 = t_38.f_8.clone();
{ let __nm_s = t_42;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_44 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_45 = { let mut __t = t_44; let __v = t_38; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
t_46 = Tstd_Tuple2_cf6f43bf { f_0: t_43, f_1: t_45 };
r_77 = { let mut __t = t_37; let __v = t_46; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_47 = __f0.clone();
t_48 = 0u8;
t_50 = 0u64;
t_51 = (t_37.len() as u64);
'l_L_52: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_50) >= (t_51)) as u8)) != 0 {
break 'l_L_52;
} else {
}
t_49 = t_37[__nm_ix(t_50)].clone();
t_53 = t_49.f_0.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_55 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_54 = __f0.clone();
r_55 = __nm_seq(&*(v_54), &*(v_47.clone()));
}
_ => {
__nm_trap();
}
}
}
t_48 = ((t_48) | (r_55));
t_50 = (t_50).wrapping_add(1u64);
}
x_56 = t_48;
if (x_56) != 0 {
t_67 = { let __c0 = v_47; let __c1 = t_38; (Arc::new(move |_a0: Tstd_Tuple2_cf6f43bf| -> Tstd_Tuple2_cf6f43bf { k_strata_storage_api_ledger_audit_lines_5f5a750f_l_57(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstd_Tuple2_cf6f43bf>) };
t_68 = Arc::new(Vec::<Tstd_Tuple2_cf6f43bf>::new());
t_69 = 0u64;
t_70 = (t_37.len() as u64);
'l_L_71: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
{ let __v = (&*(t_67.clone()))(t_37[__nm_ix(t_69)].clone()); __nm_push("strata.storage_api.ledger_audit.lines", &mut t_68, __v); }
t_69 = (t_69).wrapping_add(1u64);
}
r_76 = t_68;
} else {
t_72 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_47)) };
t_73 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_74 = { let mut __t = t_73; let __v = t_38; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
t_75 = Tstd_Tuple2_cf6f43bf { f_0: t_72, f_1: t_74 };
r_76 = { let mut __t = t_37; let __v = t_75; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
t_37 = r_77;
t_39 = (t_39).wrapping_add(1u64);
}
t_237 = { let __c0 = x_4.f_0.clone(); let __c1 = x_4.f_1.clone(); let __c2 = cp_3; let __c3 = a0; let __c4 = x_4.f_2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_cf6f43bf| -> Tstrata_storage_api_AuditEntry { k_strata_storage_api_ledger_audit_lines_5f5a750f_l_78(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstrata_storage_api_AuditEntry>) };
t_238 = Arc::new(Vec::<Tstrata_storage_api_AuditEntry>::new());
t_239 = 0u64;
t_240 = (t_37.len() as u64);
'l_L_241: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_239) >= (t_240)) as u8)) != 0 {
break 'l_L_241;
} else {
}
{ let __v = (&*(t_237.clone()))(t_37[__nm_ix(t_239)].clone()); __nm_push("strata.storage_api.ledger_audit.lines", &mut t_238, __v); }
t_239 = (t_239).wrapping_add(1u64);
}
return t_238;
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_l_141(mut a0: Tstrata_types_LedgerEntry) -> Tstrata_types_Json {
let mut t_142: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_143: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_144: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_145: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_146: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_147: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_148: Arc<str> = Arc::<str>::from("");
let mut t_149: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_150: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_151: u64 = 0u64;
let mut t_152: Big = Big::default();
let mut t_153: Arc<str> = Arc::<str>::from("");
let mut t_154: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_155: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_156: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_157: i64 = 0i64;
let mut t_158: Big = Big::default();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_161: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_162: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_163: Arc<str> = Arc::<str>::from("");
let mut r_164: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_165: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_142 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_143 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_144 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_145 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_146 = k_std_map_empty_0cbb3f3c();
t_147 = a0.f_0.clone();
t_148 = k_strata_kernel_ledger_account_key_30bdee25(t_147);
t_149 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_148)) };
t_150 = k_std_map_insert_a965dc39_u(t_145, t_146, Arc::<str>::from("account"), t_149);
t_151 = a0.f_1.clone();
t_152 = __nm_bofu(((t_151) as u128));
t_153 = __nm_bdec(t_152);
t_154 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_153)) };
t_155 = k_std_map_insert_a965dc39_u(t_144, t_150, Arc::<str>::from("sequence"), t_154);
t_156 = a0.f_2.clone();
t_157 = t_156.f_0.clone();
t_158 = __nm_bofs(((t_157) as i128));
t_159 = __nm_bdec(t_158);
t_160 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_159)) };
t_161 = k_std_map_insert_a965dc39_u(t_143, t_155, Arc::<str>::from("amount"), t_160);
t_162 = a0.f_10.clone();
{ let __nm_s = t_162;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_164 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_163 = __f0.clone();
r_164 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_163)) };
}
_ => {
__nm_trap();
}
}
}
t_165 = k_std_map_insert_a965dc39_u(t_142, t_161, Arc::<str>::from("hash"), r_164);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_165)) };
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_l_174(mut a0: Tstd_Tuple2_9317ab6a) -> Tstrata_types_Json {
let mut t_175: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_176: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_177: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_178: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_179: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_180: Arc<str> = Arc::<str>::from("");
let mut t_181: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_182: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_183: u64 = 0u64;
let mut t_184: Big = Big::default();
let mut t_185: Arc<str> = Arc::<str>::from("");
let mut t_186: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_187: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_190: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_175 = a0.f_1.clone();
t_176 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_177 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_178 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_179 = k_std_map_empty_0cbb3f3c();
t_180 = a0.f_0.clone();
t_181 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_180)) };
t_182 = k_std_map_insert_a965dc39_u(t_178, t_179, Arc::<str>::from("account"), t_181);
t_183 = t_175.f_0.clone();
t_184 = __nm_bofu(((t_183) as u128));
t_185 = __nm_bdec(t_184);
t_186 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_185)) };
t_187 = k_std_map_insert_a965dc39_u(t_177, t_182, Arc::<str>::from("sequence"), t_186);
t_188 = t_175.f_1.clone();
t_189 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_188)) };
t_190 = k_std_map_insert_a965dc39_u(t_176, t_187, Arc::<str>::from("hash"), t_189);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_190)) };
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_l_57(mut cp_60: Arc<str>, mut cp_64: Tstrata_types_LedgerEntry, mut a0: Tstd_Tuple2_cf6f43bf) -> Tstd_Tuple2_cf6f43bf {
let mut t_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut r_61: u8 = 0u8;
let mut t_62: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_63: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_66: Tstd_Tuple2_cf6f43bf = Tstd_Tuple2_cf6f43bf::__nm_zero();
t_58 = a0.f_0.clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_61 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_59 = __f0.clone();
r_61 = __nm_seq(&*(v_59), &*(cp_60));
}
_ => {
__nm_trap();
}
}
}
if (r_61) != 0 {
t_62 = a0.f_0.clone();
t_63 = a0.f_1.clone();
t_65 = { let mut __t = t_63; let __v = cp_64; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
r_66 = Tstd_Tuple2_cf6f43bf { f_0: t_62, f_1: t_65 };
} else {
r_66 = a0;
}
return r_66;
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_l_78(mut cp_109: Arc<str>, mut cp_112: Tstd_Option_ac72a09a, mut cp_116: Tstrata_types_Context, mut cp_133: Tstrata_types_StateDelta, mut cp_205: Tstd_Option_ac72a09a, mut a0: Tstd_Tuple2_cf6f43bf) -> Tstrata_storage_api_AuditEntry {
let mut t_79: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_80: Tstd_Map_663e3220 = Tstd_Map_663e3220::__nm_zero();
let mut t_81: Tstd_Map_663e3220 = Tstd_Map_663e3220::__nm_zero();
let mut t_82: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_83: u64 = 0u64;
let mut t_84: u64 = 0u64;
let mut t_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_89: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: u64 = 0u64;
let mut t_92: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_93: Tstd_Map_663e3220 = Tstd_Map_663e3220::__nm_zero();
let mut x_94: Tstd_Map_663e3220 = Tstd_Map_663e3220::__nm_zero();
let mut t_95: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_96: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_98: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_99: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_100: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_101: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_102: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_103: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_104: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_105: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_106: Arc<str> = Arc::<str>::from("");
let mut r_107: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_108: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_110: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_111: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut r_114: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_115: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_119: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_120: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_121: Big = Big::default();
let mut t_122: Big = Big::default();
let mut t_123: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_126: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_127: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_128: i64 = 0i64;
let mut t_129: Big = Big::default();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_132: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_134: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_135: u64 = 0u64;
let mut t_136: Big = Big::default();
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_139: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_140: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_166: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>);
let mut t_167: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_168: u64 = 0u64;
let mut t_169: u64 = 0u64;
let mut t_171: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_172: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_173: Arc<Vec<Tstd_Tuple2_9317ab6a>> = Arc::new(Vec::new());
let mut t_191: Arc<dyn Fn(Tstd_Tuple2_9317ab6a) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Tuple2_9317ab6a| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_9317ab6a) -> Tstrata_types_Json>);
let mut t_192: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_193: u64 = 0u64;
let mut t_194: u64 = 0u64;
let mut t_196: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_197: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_198: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_199: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_200: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_201: Arc<str> = Arc::<str>::from("");
let mut t_202: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_203: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_204: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_206: Arc<str> = Arc::<str>::from("");
let mut t_207: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_208: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_209: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_210: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_211: Arc<str> = Arc::<str>::from("");
let mut t_212: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_213: i64 = 0i64;
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_216: u8 = 0u8;
let mut t_217: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_218: u64 = 0u64;
let mut t_219: u64 = 0u64;
let mut t_221: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_222: u64 = 0u64;
let mut r_223: u8 = 0u8;
let mut x_224: u8 = 0u8;
let mut t_225: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_226: u8 = 0u8;
let mut t_227: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_228: u64 = 0u64;
let mut t_229: u64 = 0u64;
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: u8 = 0u8;
let mut x_233: u8 = 0u8;
let mut r_234: Arc<str> = Arc::<str>::from("");
let mut r_235: Arc<str> = Arc::<str>::from("");
let mut t_236: Arc<str> = Arc::<str>::from("");
t_79 = a0.f_1.clone();
t_80 = k_std_map_empty_2ab0e736();
t_81 = t_80;
t_83 = 0u64;
t_84 = (t_79.len() as u64);
'l_L_85: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_83) >= (t_84)) as u8)) != 0 {
break 'l_L_85;
} else {
}
t_82 = t_79[__nm_ix(t_83)].clone();
t_86 = t_82.f_10.clone();
{ let __nm_s = t_86;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_93 = t_81;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_87 = __f0.clone();
t_88 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_89 = t_82.f_0.clone();
t_90 = k_strata_kernel_ledger_account_key_30bdee25(t_89);
t_91 = t_82.f_1.clone();
t_92 = Tstd_Tuple2_c305c835 { f_0: t_91, f_1: v_87 };
r_93 = k_std_map_insert_4c71cf20_u(t_88, t_81, t_90, t_92);
}
_ => {
__nm_trap();
}
}
}
t_81 = r_93;
t_83 = (t_83).wrapping_add(1u64);
}
x_94 = t_81;
t_95 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_96 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_97 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_98 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_99 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_100 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_101 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_102 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_103 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_104 = k_std_map_empty_0cbb3f3c();
t_105 = a0.f_0.clone();
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_107 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_106 = __f0.clone();
r_107 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_106)) };
}
_ => {
__nm_trap();
}
}
}
t_108 = k_std_map_insert_a965dc39_u(t_103, t_104, Arc::<str>::from("transaction"), r_107);
t_110 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(cp_109)) };
t_111 = k_std_map_insert_a965dc39_u(t_102, t_108, Arc::<str>::from("operation"), t_110);
{ let __nm_s = cp_112;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_114 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_113 = __f0.clone();
r_114 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_113)) };
}
_ => {
__nm_trap();
}
}
}
t_115 = k_std_map_insert_a965dc39_u(t_101, t_111, Arc::<str>::from("idempotency_key"), r_114);
t_117 = cp_116.f_4.clone();
t_118 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_117)) };
t_119 = k_std_map_insert_a965dc39_u(t_100, t_115, Arc::<str>::from("correlation"), t_118);
t_120 = a0.f_1.clone();
t_121 = Big::S(0i64);
t_122 = __nm_bofu((((t_120.len() as u64)) as u128));
if (((__nm_blt(t_121.clone(), Big::S(0i64))) | (__nm_ble(t_122, t_121.clone())))) != 0 {
__nm_fail("strata.storage_api.ledger_audit.lines", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_123 = t_120[__nm_ix(((__nm_btos(t_121)) as u64))].clone();
t_124 = t_123.f_4.clone();
t_125 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_124)) };
t_126 = k_std_map_insert_a965dc39_u(t_99, t_119, Arc::<str>::from("reason"), t_125);
t_127 = cp_116.f_3.clone();
t_128 = t_127.f_0.clone();
t_129 = __nm_bofs(((t_128) as i128));
t_130 = __nm_bdec(t_129);
t_131 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_130)) };
t_132 = k_std_map_insert_a965dc39_u(t_98, t_126, Arc::<str>::from("at"), t_131);
t_134 = cp_133.f_2.clone();
t_135 = t_134.f_0.clone();
t_136 = __nm_bofu(((t_135) as u128));
t_137 = __nm_bdec(t_136);
t_138 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_137)) };
t_139 = k_std_map_insert_a965dc39_u(t_97, t_132, Arc::<str>::from("revision"), t_138);
t_140 = a0.f_1.clone();
t_166 = { (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstrata_types_Json { k_strata_storage_api_ledger_audit_lines_5f5a750f_l_141(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>) };
t_167 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_168 = 0u64;
t_169 = (t_140.len() as u64);
'l_L_170: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_168) >= (t_169)) as u8)) != 0 {
break 'l_L_170;
} else {
}
{ let __v = (&*(t_166.clone()))(t_140[__nm_ix(t_168)].clone()); __nm_push("strata.storage_api.ledger_audit.lines", &mut t_167, __v); }
t_168 = (t_168).wrapping_add(1u64);
}
t_171 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_167)) };
t_172 = k_std_map_insert_a965dc39_u(t_96, t_139, Arc::<str>::from("entries"), t_171);
t_173 = k_std_map_entries_46b34031(x_94);
t_191 = { (Arc::new(move |_a0: Tstd_Tuple2_9317ab6a| -> Tstrata_types_Json { k_strata_storage_api_ledger_audit_lines_5f5a750f_l_174(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_9317ab6a) -> Tstrata_types_Json>) };
t_192 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_193 = 0u64;
t_194 = (t_173.len() as u64);
'l_L_195: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_193) >= (t_194)) as u8)) != 0 {
break 'l_L_195;
} else {
}
{ let __v = (&*(t_191.clone()))(t_173[__nm_ix(t_193)].clone()); __nm_push("strata.storage_api.ledger_audit.lines", &mut t_192, __v); }
t_193 = (t_193).wrapping_add(1u64);
}
t_196 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_192)) };
x_197 = k_std_map_insert_a965dc39_u(t_95, t_172, Arc::<str>::from("anchors"), t_196);
t_198 = cp_116.f_1.clone();
{ let __nm_s = t_198;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_203 = x_197;
}
__nm_Tstrata_types_Principal::C1 => {
r_203 = x_197;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_199 = __f0.clone();
t_200 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_201 = v_199.f_0.clone();
t_202 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_201)) };
r_203 = k_std_map_insert_a965dc39_u(t_200, x_197, Arc::<str>::from("actor"), t_202);
}
_ => {
__nm_trap();
}
}
}
x_204 = r_203;
{ let __nm_s = cp_205;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_209 = x_204;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_206 = __f0.clone();
t_207 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_208 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_206)) };
r_209 = k_std_map_insert_a965dc39_u(t_207, x_204, Arc::<str>::from("principal"), t_208);
}
_ => {
__nm_trap();
}
}
}
t_210 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_209)) };
x_211 = k_strata_kernel_json_text_9f83c7e0(t_210);
t_212 = cp_116.f_3.clone();
t_213 = t_212.f_0.clone();
t_214 = k_strata_storage_api_ledger_audit_KIND_24e505f9(0u8);
t_215 = a0.f_1.clone();
t_216 = 1u8;
t_218 = 0u64;
t_219 = (t_215.len() as u64);
'l_L_220: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_218) >= (t_219)) as u8)) != 0 {
break 'l_L_220;
} else {
}
t_217 = t_215[__nm_ix(t_218)].clone();
t_221 = t_217.f_7.clone();
{ let __nm_s = t_221;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_223 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_222 = __f0.clone();
r_223 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_216 = ((t_216) & (r_223));
t_218 = (t_218).wrapping_add(1u64);
}
x_224 = t_216;
t_225 = a0.f_1.clone();
t_226 = 1u8;
t_228 = 0u64;
t_229 = (t_225.len() as u64);
'l_L_230: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_228) >= (t_229)) as u8)) != 0 {
break 'l_L_230;
} else {
}
t_227 = t_225[__nm_ix(t_228)].clone();
t_231 = t_227.f_4.clone();
t_232 = __nm_seq(&*(t_231), &*(Arc::<str>::from("expiry")));
t_226 = ((t_226) & (t_232));
t_228 = (t_228).wrapping_add(1u64);
}
x_233 = t_226;
if (x_224) != 0 {
r_235 = k_strata_storage_api_ledger_audit_REVERSAL_25c83b4b(0u8);
} else {
if (x_233) != 0 {
r_234 = k_strata_storage_api_ledger_audit_EXPIRY_4a167cd9(0u8);
} else {
r_234 = k_strata_storage_api_ledger_audit_POSTING_97d97c99(0u8);
}
r_235 = r_234;
}
t_236 = cp_116.f_4.clone();
return Tstrata_storage_api_AuditEntry { f_0: t_213, f_1: t_214, f_2: r_235, f_3: t_236, f_4: x_211 };
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_u(mut a0: Tstrata_types_Intent, mut a1: Tstrata_types_Context, mut a2: Tstrata_types_StateDelta) -> Arc<Vec<Tstrata_storage_api_AuditEntry>> {
let mut x_0: Tstrata_storage_api_ledger_audit_Header = Tstrata_storage_api_ledger_audit_Header::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_15: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_16: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_17: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_20: u64 = 0u64;
let mut v_21: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_22: Tstrata_types_LedgerAccount = Tstrata_types_LedgerAccount::__nm_zero();
let mut v_23: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut v_24: Tstrata_types_LedgerLimit = Tstrata_types_LedgerLimit::__nm_zero();
let mut v_25: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_26: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_27: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut r_28: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut v_29: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_30: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut x_31: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut t_34: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut t_38: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_42: Tstd_Tuple2_cf6f43bf = Tstd_Tuple2_cf6f43bf::__nm_zero();
let mut v_43: Arc<str> = Arc::<str>::from("");
let mut t_44: u8 = 0u8;
let mut t_45: Tstd_Tuple2_cf6f43bf = Tstd_Tuple2_cf6f43bf::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut t_49: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_50: Arc<str> = Arc::<str>::from("");
let mut r_51: u8 = 0u8;
let mut x_52: u8 = 0u8;
let mut t_63: Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstd_Tuple2_cf6f43bf> = (Arc::new(|_p0: Tstd_Tuple2_cf6f43bf| -> Tstd_Tuple2_cf6f43bf { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstd_Tuple2_cf6f43bf>);
let mut t_64: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut t_68: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_69: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_71: Tstd_Tuple2_cf6f43bf = Tstd_Tuple2_cf6f43bf::__nm_zero();
let mut r_72: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut r_73: Arc<Vec<Tstd_Tuple2_cf6f43bf>> = Arc::new(Vec::new());
let mut t_233: Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstrata_storage_api_AuditEntry> = (Arc::new(|_p0: Tstd_Tuple2_cf6f43bf| -> Tstrata_storage_api_AuditEntry { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstrata_storage_api_AuditEntry>);
let mut t_234: Arc<Vec<Tstrata_storage_api_AuditEntry>> = Arc::new(Vec::new());
let mut t_235: u64 = 0u64;
let mut t_236: u64 = 0u64;
x_0 = k_strata_storage_api_ledger_audit_header_o_6fde9a10_u(a0, a1.clone());
t_1 = a2.f_5.clone();
t_2 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_8 = __f0.clone();
r_30 = t_3;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_9 = __f0.clone();
r_30 = t_3;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_30 = t_3;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_12 = __f0.clone();
r_30 = t_3;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_30 = t_3;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_15 = __f0.clone();
r_30 = t_3;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_16 = __f0.clone();
v_17 = __f1.clone();
v_18 = __f2.clone();
r_30 = t_3;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_30 = t_3;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_21 = __f0.clone();
{ let __nm_s = v_21;
match &*__nm_s.v {
__nm_Tstrata_types_LedgerDelta::C0(__f0) => {
v_22 = __f0.clone();
r_28 = t_3;
}
__nm_Tstrata_types_LedgerDelta::C1(__f0) => {
v_23 = __f0.clone();
r_28 = { let mut __t = t_3; let __v = v_23; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
}
__nm_Tstrata_types_LedgerDelta::C2(__f0) => {
v_24 = __f0.clone();
r_28 = t_3;
}
__nm_Tstrata_types_LedgerDelta::C3(__f0, __f1, __f2) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
v_27 = __f2.clone();
r_28 = t_3;
}
_ => {
__nm_trap();
}
}
}
r_30 = r_28;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_29 = __f0.clone();
r_30 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_30;
t_5 = (t_5).wrapping_add(1u64);
}
x_31 = t_3;
t_32 = Arc::new(Vec::<Tstd_Tuple2_cf6f43bf>::new());
t_33 = t_32;
t_35 = 0u64;
t_36 = (x_31.len() as u64);
'l_L_37: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = x_31[__nm_ix(t_35)].clone();
t_38 = t_34.f_8.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
t_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_40 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_41 = { let mut __t = t_40; let __v = t_34; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
t_42 = Tstd_Tuple2_cf6f43bf { f_0: t_39, f_1: t_41 };
r_73 = { let mut __t = t_33; let __v = t_42; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_43 = __f0.clone();
t_44 = 0u8;
t_46 = 0u64;
t_47 = (t_33.len() as u64);
'l_L_48: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = t_33[__nm_ix(t_46)].clone();
t_49 = t_45.f_0.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_51 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_50 = __f0.clone();
r_51 = __nm_seq(&*(v_50), &*(v_43.clone()));
}
_ => {
__nm_trap();
}
}
}
t_44 = ((t_44) | (r_51));
t_46 = (t_46).wrapping_add(1u64);
}
x_52 = t_44;
if (x_52) != 0 {
t_63 = { let __c0 = v_43; let __c1 = t_34; (Arc::new(move |_a0: Tstd_Tuple2_cf6f43bf| -> Tstd_Tuple2_cf6f43bf { k_strata_storage_api_ledger_audit_lines_5f5a750f_u_l_53(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstd_Tuple2_cf6f43bf>) };
t_64 = Arc::new(Vec::<Tstd_Tuple2_cf6f43bf>::new());
t_65 = 0u64;
t_66 = (t_33.len() as u64);
'l_L_67: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
{ let __v = (&*(t_63.clone()))(t_33[__nm_ix(t_65)].clone()); __nm_push("strata.storage_api.ledger_audit.lines", &mut t_64, __v); }
t_65 = (t_65).wrapping_add(1u64);
}
r_72 = t_64;
} else {
t_68 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_43)) };
t_69 = Arc::new(Vec::<Tstrata_types_LedgerEntry>::new());
t_70 = { let mut __t = t_69; let __v = t_34; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
t_71 = Tstd_Tuple2_cf6f43bf { f_0: t_68, f_1: t_70 };
r_72 = { let mut __t = t_33; let __v = t_71; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
t_33 = r_73;
t_35 = (t_35).wrapping_add(1u64);
}
t_233 = { let __c0 = x_0.f_0.clone(); let __c1 = x_0.f_1.clone(); let __c2 = a1; let __c3 = a2; let __c4 = x_0.f_2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_cf6f43bf| -> Tstrata_storage_api_AuditEntry { k_strata_storage_api_ledger_audit_lines_5f5a750f_u_l_74(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_cf6f43bf) -> Tstrata_storage_api_AuditEntry>) };
t_234 = Arc::new(Vec::<Tstrata_storage_api_AuditEntry>::new());
t_235 = 0u64;
t_236 = (t_33.len() as u64);
'l_L_237: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_235) >= (t_236)) as u8)) != 0 {
break 'l_L_237;
} else {
}
{ let __v = (&*(t_233.clone()))(t_33[__nm_ix(t_235)].clone()); __nm_push("strata.storage_api.ledger_audit.lines", &mut t_234, __v); }
t_235 = (t_235).wrapping_add(1u64);
}
return t_234;
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_u_l_137(mut a0: Tstrata_types_LedgerEntry) -> Tstrata_types_Json {
let mut t_138: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_139: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_140: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_141: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_142: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_143: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_146: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_147: u64 = 0u64;
let mut t_148: Big = Big::default();
let mut t_149: Arc<str> = Arc::<str>::from("");
let mut t_150: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_151: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_152: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut t_153: i64 = 0i64;
let mut t_154: Big = Big::default();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_157: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_158: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_159: Arc<str> = Arc::<str>::from("");
let mut r_160: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_161: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_138 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_139 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_140 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_141 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_142 = k_std_map_empty_0cbb3f3c();
t_143 = a0.f_0.clone();
t_144 = k_strata_kernel_ledger_account_key_30bdee25(t_143);
t_145 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_144)) };
t_146 = k_std_map_insert_a965dc39_u(t_141, t_142, Arc::<str>::from("account"), t_145);
t_147 = a0.f_1.clone();
t_148 = __nm_bofu(((t_147) as u128));
t_149 = __nm_bdec(t_148);
t_150 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_149)) };
t_151 = k_std_map_insert_a965dc39_u(t_140, t_146, Arc::<str>::from("sequence"), t_150);
t_152 = a0.f_2.clone();
t_153 = t_152.f_0.clone();
t_154 = __nm_bofs(((t_153) as i128));
t_155 = __nm_bdec(t_154);
t_156 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_155)) };
t_157 = k_std_map_insert_a965dc39_u(t_139, t_151, Arc::<str>::from("amount"), t_156);
t_158 = a0.f_10.clone();
{ let __nm_s = t_158;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_160 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_159 = __f0.clone();
r_160 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_159)) };
}
_ => {
__nm_trap();
}
}
}
t_161 = k_std_map_insert_a965dc39_u(t_138, t_157, Arc::<str>::from("hash"), r_160);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_161)) };
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_u_l_170(mut a0: Tstd_Tuple2_9317ab6a) -> Tstrata_types_Json {
let mut t_171: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut t_172: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_173: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_174: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_175: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_178: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_179: u64 = 0u64;
let mut t_180: Big = Big::default();
let mut t_181: Arc<str> = Arc::<str>::from("");
let mut t_182: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_183: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_186: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_171 = a0.f_1.clone();
t_172 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_173 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_174 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_175 = k_std_map_empty_0cbb3f3c();
t_176 = a0.f_0.clone();
t_177 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_176)) };
t_178 = k_std_map_insert_a965dc39_u(t_174, t_175, Arc::<str>::from("account"), t_177);
t_179 = t_171.f_0.clone();
t_180 = __nm_bofu(((t_179) as u128));
t_181 = __nm_bdec(t_180);
t_182 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_181)) };
t_183 = k_std_map_insert_a965dc39_u(t_173, t_178, Arc::<str>::from("sequence"), t_182);
t_184 = t_171.f_1.clone();
t_185 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_184)) };
t_186 = k_std_map_insert_a965dc39_u(t_172, t_183, Arc::<str>::from("hash"), t_185);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_186)) };
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_u_l_53(mut cp_56: Arc<str>, mut cp_60: Tstrata_types_LedgerEntry, mut a0: Tstd_Tuple2_cf6f43bf) -> Tstd_Tuple2_cf6f43bf {
let mut t_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_55: Arc<str> = Arc::<str>::from("");
let mut r_57: u8 = 0u8;
let mut t_58: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_59: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut r_62: Tstd_Tuple2_cf6f43bf = Tstd_Tuple2_cf6f43bf::__nm_zero();
t_54 = a0.f_0.clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_57 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_55 = __f0.clone();
r_57 = __nm_seq(&*(v_55), &*(cp_56));
}
_ => {
__nm_trap();
}
}
}
if (r_57) != 0 {
t_58 = a0.f_0.clone();
t_59 = a0.f_1.clone();
t_61 = { let mut __t = t_59; let __v = cp_60; __nm_push("strata.storage_api.ledger_audit.lines", &mut __t, __v); __t };
r_62 = Tstd_Tuple2_cf6f43bf { f_0: t_58, f_1: t_61 };
} else {
r_62 = a0;
}
return r_62;
}

pub fn k_strata_storage_api_ledger_audit_lines_5f5a750f_u_l_74(mut cp_105: Arc<str>, mut cp_108: Tstd_Option_ac72a09a, mut cp_112: Tstrata_types_Context, mut cp_129: Tstrata_types_StateDelta, mut cp_201: Tstd_Option_ac72a09a, mut a0: Tstd_Tuple2_cf6f43bf) -> Tstrata_storage_api_AuditEntry {
let mut t_75: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_76: Tstd_Map_663e3220 = Tstd_Map_663e3220::__nm_zero();
let mut t_77: Tstd_Map_663e3220 = Tstd_Map_663e3220::__nm_zero();
let mut t_78: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut t_82: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_85: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: u64 = 0u64;
let mut t_88: Tstd_Tuple2_c305c835 = Tstd_Tuple2_c305c835::__nm_zero();
let mut r_89: Tstd_Map_663e3220 = Tstd_Map_663e3220::__nm_zero();
let mut x_90: Tstd_Map_663e3220 = Tstd_Map_663e3220::__nm_zero();
let mut t_91: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_92: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_93: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_94: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_95: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_96: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_98: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_99: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_101: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_102: Arc<str> = Arc::<str>::from("");
let mut r_103: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_104: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_106: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_107: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_109: Arc<str> = Arc::<str>::from("");
let mut r_110: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_111: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_115: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_116: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_117: Big = Big::default();
let mut t_118: Big = Big::default();
let mut t_119: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_122: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_123: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_124: i64 = 0i64;
let mut t_125: Big = Big::default();
let mut t_126: Arc<str> = Arc::<str>::from("");
let mut t_127: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_128: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_130: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_131: u64 = 0u64;
let mut t_132: Big = Big::default();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_135: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_162: Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_LedgerEntry| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>);
let mut t_163: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_164: u64 = 0u64;
let mut t_165: u64 = 0u64;
let mut t_167: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_168: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_169: Arc<Vec<Tstd_Tuple2_9317ab6a>> = Arc::new(Vec::new());
let mut t_187: Arc<dyn Fn(Tstd_Tuple2_9317ab6a) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstd_Tuple2_9317ab6a| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_9317ab6a) -> Tstrata_types_Json>);
let mut t_188: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_189: u64 = 0u64;
let mut t_190: u64 = 0u64;
let mut t_192: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_193: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_194: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_195: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_196: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_199: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_200: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_202: Arc<str> = Arc::<str>::from("");
let mut t_203: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_204: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_205: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_206: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_209: i64 = 0i64;
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_212: u8 = 0u8;
let mut t_213: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_214: u64 = 0u64;
let mut t_215: u64 = 0u64;
let mut t_217: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_218: u64 = 0u64;
let mut r_219: u8 = 0u8;
let mut x_220: u8 = 0u8;
let mut t_221: Arc<Vec<Tstrata_types_LedgerEntry>> = Arc::new(Vec::new());
let mut t_222: u8 = 0u8;
let mut t_223: Tstrata_types_LedgerEntry = Tstrata_types_LedgerEntry::__nm_zero();
let mut t_224: u64 = 0u64;
let mut t_225: u64 = 0u64;
let mut t_227: Arc<str> = Arc::<str>::from("");
let mut t_228: u8 = 0u8;
let mut x_229: u8 = 0u8;
let mut r_230: Arc<str> = Arc::<str>::from("");
let mut r_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
t_75 = a0.f_1.clone();
t_76 = k_std_map_empty_2ab0e736();
t_77 = t_76;
t_79 = 0u64;
t_80 = (t_75.len() as u64);
'l_L_81: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = t_75[__nm_ix(t_79)].clone();
t_82 = t_78.f_10.clone();
{ let __nm_s = t_82;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_89 = t_77;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_83 = __f0.clone();
t_84 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_85 = t_78.f_0.clone();
t_86 = k_strata_kernel_ledger_account_key_30bdee25(t_85);
t_87 = t_78.f_1.clone();
t_88 = Tstd_Tuple2_c305c835 { f_0: t_87, f_1: v_83 };
r_89 = k_std_map_insert_4c71cf20_u(t_84, t_77, t_86, t_88);
}
_ => {
__nm_trap();
}
}
}
t_77 = r_89;
t_79 = (t_79).wrapping_add(1u64);
}
x_90 = t_77;
t_91 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_92 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_93 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_94 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_95 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_96 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_97 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_98 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_99 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_100 = k_std_map_empty_0cbb3f3c();
t_101 = a0.f_0.clone();
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_103 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_102 = __f0.clone();
r_103 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_102)) };
}
_ => {
__nm_trap();
}
}
}
t_104 = k_std_map_insert_a965dc39_u(t_99, t_100, Arc::<str>::from("transaction"), r_103);
t_106 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(cp_105)) };
t_107 = k_std_map_insert_a965dc39_u(t_98, t_104, Arc::<str>::from("operation"), t_106);
{ let __nm_s = cp_108;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_110 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_109 = __f0.clone();
r_110 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_109)) };
}
_ => {
__nm_trap();
}
}
}
t_111 = k_std_map_insert_a965dc39_u(t_97, t_107, Arc::<str>::from("idempotency_key"), r_110);
t_113 = cp_112.f_4.clone();
t_114 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_113)) };
t_115 = k_std_map_insert_a965dc39_u(t_96, t_111, Arc::<str>::from("correlation"), t_114);
t_116 = a0.f_1.clone();
t_117 = Big::S(0i64);
t_118 = __nm_bofu((((t_116.len() as u64)) as u128));
if (((__nm_blt(t_117.clone(), Big::S(0i64))) | (__nm_ble(t_118, t_117.clone())))) != 0 {
__nm_fail("strata.storage_api.ledger_audit.lines", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_119 = t_116[__nm_ix(((__nm_btos(t_117)) as u64))].clone();
t_120 = t_119.f_4.clone();
t_121 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_120)) };
t_122 = k_std_map_insert_a965dc39_u(t_95, t_115, Arc::<str>::from("reason"), t_121);
t_123 = cp_112.f_3.clone();
t_124 = t_123.f_0.clone();
t_125 = __nm_bofs(((t_124) as i128));
t_126 = __nm_bdec(t_125);
t_127 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_126)) };
t_128 = k_std_map_insert_a965dc39_u(t_94, t_122, Arc::<str>::from("at"), t_127);
t_130 = cp_129.f_2.clone();
t_131 = t_130.f_0.clone();
t_132 = __nm_bofu(((t_131) as u128));
t_133 = __nm_bdec(t_132);
t_134 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(t_133)) };
t_135 = k_std_map_insert_a965dc39_u(t_93, t_128, Arc::<str>::from("revision"), t_134);
t_136 = a0.f_1.clone();
t_162 = { (Arc::new(move |_a0: Tstrata_types_LedgerEntry| -> Tstrata_types_Json { k_strata_storage_api_ledger_audit_lines_5f5a750f_u_l_137(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerEntry) -> Tstrata_types_Json>) };
t_163 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_164 = 0u64;
t_165 = (t_136.len() as u64);
'l_L_166: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_164) >= (t_165)) as u8)) != 0 {
break 'l_L_166;
} else {
}
{ let __v = (&*(t_162.clone()))(t_136[__nm_ix(t_164)].clone()); __nm_push("strata.storage_api.ledger_audit.lines", &mut t_163, __v); }
t_164 = (t_164).wrapping_add(1u64);
}
t_167 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_163)) };
t_168 = k_std_map_insert_a965dc39_u(t_92, t_135, Arc::<str>::from("entries"), t_167);
t_169 = k_std_map_entries_46b34031(x_90);
t_187 = { (Arc::new(move |_a0: Tstd_Tuple2_9317ab6a| -> Tstrata_types_Json { k_strata_storage_api_ledger_audit_lines_5f5a750f_u_l_170(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_9317ab6a) -> Tstrata_types_Json>) };
t_188 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_189 = 0u64;
t_190 = (t_169.len() as u64);
'l_L_191: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_189) >= (t_190)) as u8)) != 0 {
break 'l_L_191;
} else {
}
{ let __v = (&*(t_187.clone()))(t_169[__nm_ix(t_189)].clone()); __nm_push("strata.storage_api.ledger_audit.lines", &mut t_188, __v); }
t_189 = (t_189).wrapping_add(1u64);
}
t_192 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_188)) };
x_193 = k_std_map_insert_a965dc39_u(t_91, t_168, Arc::<str>::from("anchors"), t_192);
t_194 = cp_112.f_1.clone();
{ let __nm_s = t_194;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_199 = x_193;
}
__nm_Tstrata_types_Principal::C1 => {
r_199 = x_193;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_195 = __f0.clone();
t_196 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_197 = v_195.f_0.clone();
t_198 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_197)) };
r_199 = k_std_map_insert_a965dc39_u(t_196, x_193, Arc::<str>::from("actor"), t_198);
}
_ => {
__nm_trap();
}
}
}
x_200 = r_199;
{ let __nm_s = cp_201;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_205 = x_200;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_202 = __f0.clone();
t_203 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_204 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_202)) };
r_205 = k_std_map_insert_a965dc39_u(t_203, x_200, Arc::<str>::from("principal"), t_204);
}
_ => {
__nm_trap();
}
}
}
t_206 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_205)) };
x_207 = k_strata_kernel_json_text_9f83c7e0(t_206);
t_208 = cp_112.f_3.clone();
t_209 = t_208.f_0.clone();
t_210 = k_strata_storage_api_ledger_audit_KIND_24e505f9(0u8);
t_211 = a0.f_1.clone();
t_212 = 1u8;
t_214 = 0u64;
t_215 = (t_211.len() as u64);
'l_L_216: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_214) >= (t_215)) as u8)) != 0 {
break 'l_L_216;
} else {
}
t_213 = t_211[__nm_ix(t_214)].clone();
t_217 = t_213.f_7.clone();
{ let __nm_s = t_217;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_219 = 0u8;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_218 = __f0.clone();
r_219 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_212 = ((t_212) & (r_219));
t_214 = (t_214).wrapping_add(1u64);
}
x_220 = t_212;
t_221 = a0.f_1.clone();
t_222 = 1u8;
t_224 = 0u64;
t_225 = (t_221.len() as u64);
'l_L_226: loop {
__nm_tick("strata.storage_api.ledger_audit.lines");
if ((((t_224) >= (t_225)) as u8)) != 0 {
break 'l_L_226;
} else {
}
t_223 = t_221[__nm_ix(t_224)].clone();
t_227 = t_223.f_4.clone();
t_228 = __nm_seq(&*(t_227), &*(Arc::<str>::from("expiry")));
t_222 = ((t_222) & (t_228));
t_224 = (t_224).wrapping_add(1u64);
}
x_229 = t_222;
if (x_220) != 0 {
r_231 = k_strata_storage_api_ledger_audit_REVERSAL_25c83b4b(0u8);
} else {
if (x_229) != 0 {
r_230 = k_strata_storage_api_ledger_audit_EXPIRY_4a167cd9(0u8);
} else {
r_230 = k_strata_storage_api_ledger_audit_POSTING_97d97c99(0u8);
}
r_231 = r_230;
}
t_232 = cp_112.f_4.clone();
return Tstrata_storage_api_AuditEntry { f_0: t_209, f_1: t_210, f_2: r_231, f_3: t_232, f_4: x_207 };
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

pub fn k_strata_storage_api_partial_state_54a8de21(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstrata_types_State> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_StateNeed>>| -> Tstrata_types_State { k_strata_storage_api_partial_state_54a8de21_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_StateNeed>>) -> Tstrata_types_State>) };
}

pub fn k_strata_storage_api_partial_state_54a8de21_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstrata_types_State {
let mut t_2: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_3: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_4: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut x_5: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_6: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_7: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut v_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_14: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_16: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_18: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: u64 = 0u64;
let mut t_27: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_28: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_30: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_31: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_34: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_36: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_37: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_38: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_39: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_40: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_41: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_42: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_43: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_45: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_46: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_53: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_54: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_55: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_56: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_57: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_58: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_62: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut t_67: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_68: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_69: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_70: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_71: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_72: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_73: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_74: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_75: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_76: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_77: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_78: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_79: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_80: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_81: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_82: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_83: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_86: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_87: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_88: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_89: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_90: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_91: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_92: u64 = 0u64;
let mut t_93: u64 = 0u64;
let mut t_95: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_98: u64 = 0u64;
let mut t_99: u64 = 0u64;
let mut t_100: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_101: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_102: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_103: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_104: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_106: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_107: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_108: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_109: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_110: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_111: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_112: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_113: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_114: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_115: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_116: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_117: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_118: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_119: u32 = 0u32;
let mut t_127: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_128: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_129: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_130: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_131: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_132: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_133: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_134: Big = Big::default();
let mut t_135: Big = Big::default();
let mut x_136: Big = Big::default();
let mut t_137: Big = Big::default();
let mut t_138: Big = Big::default();
let mut t_139: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_140: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_141: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_142: u64 = 0u64;
let mut t_143: u64 = 0u64;
let mut t_145: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_148: u64 = 0u64;
let mut t_149: u64 = 0u64;
let mut t_150: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_151: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_152: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_153: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_154: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_155: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_156: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_157: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_158: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_159: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_160: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_161: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_162: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_163: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_164: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_165: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_166: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_167: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_168: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_177: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_178: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_179: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_180: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_181: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_182: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_183: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_184: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_185: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_186: u64 = 0u64;
let mut t_187: u64 = 0u64;
let mut t_189: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_192: u64 = 0u64;
let mut t_193: u64 = 0u64;
let mut t_194: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_195: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_196: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_197: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_198: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_199: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_200: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_201: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_202: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_203: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_204: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_205: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_206: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_207: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_208: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_209: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_210: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_211: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_212: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_213: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_214: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_215: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut r_216: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_217: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_218: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut r_219: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_220: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_221: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_222: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_223: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_224: u8 = 0u8;
let mut v_225: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_226: u32 = 0u32;
let mut t_227: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_228: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_229: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_230: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_231: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_232: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_233: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_234: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_235: u64 = 0u64;
let mut t_236: u64 = 0u64;
let mut t_238: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_241: u64 = 0u64;
let mut t_242: u64 = 0u64;
let mut t_243: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_244: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_245: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_246: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_247: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_248: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_249: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_250: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_251: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_252: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_253: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_254: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_255: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_256: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_257: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_258: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_259: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_260: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_261: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_262: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_263: Arc<str> = Arc::<str>::from("");
let mut v_264: u8 = 0u8;
let mut v_265: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_266: u32 = 0u32;
let mut t_267: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_268: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_269: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_270: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_271: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_272: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_273: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_274: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_275: u64 = 0u64;
let mut t_276: u64 = 0u64;
let mut t_278: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_279: Arc<str> = Arc::<str>::from("");
let mut t_280: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_281: u64 = 0u64;
let mut t_282: u64 = 0u64;
let mut t_283: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_284: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_285: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_286: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_287: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_288: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_289: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_290: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_291: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_292: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_293: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_294: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_295: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_296: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_297: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_298: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_299: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_300: Arc<str> = Arc::<str>::from("");
let mut t_301: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_302: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_303: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_304: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut v_305: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_306: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_307: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_308: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut r_309: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_310: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_311: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_312: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_313: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_314: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_315: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_316: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_317: Arc<str> = Arc::<str>::from("");
let mut t_318: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_319: u64 = 0u64;
let mut t_320: u64 = 0u64;
let mut t_321: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_322: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_323: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_324: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_325: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_326: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_327: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_328: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_329: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_330: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_331: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_332: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
t_2 = k_std_map_empty_9d4dbf2a();
t_3 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
t_4 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
x_5 = Tstrata_types_TenantState { f_7: t_2, f_9: t_3, f_10: t_4, ..cp_1.clone() };
t_6 = x_5;
t_8 = 0u64;
t_9 = (a0.len() as u64);
'l_L_10: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = a0[__nm_ix(t_8)].clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
t_13 = k_strata_kernel_state_TenantState_record_0f3416b9_u(cp_1.clone(), v_11, v_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_16 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_14 = __f0.clone();
t_15 = Arc::new(Vec::<Tstrata_types_Record>::new());
r_16 = { let mut __t = t_15; let __v = v_14; __nm_push("strata.storage_api.partial_state", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_17 = t_6;
t_19 = 0u64;
t_20 = (r_16.len() as u64);
'l_L_21: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = r_16[__nm_ix(t_19)].clone();
t_22 = t_17.f_0.clone();
t_23 = t_17.f_1.clone();
t_24 = t_17.f_2.clone();
t_25 = t_17.f_3.clone();
t_26 = t_17.f_4.clone();
t_27 = t_17.f_5.clone();
t_28 = t_17.f_6.clone();
t_29 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_30 = t_17.f_7.clone();
t_31 = t_18.f_1.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_34 = t_17.f_7.clone();
t_35 = t_18.f_1.clone();
t_36 = k_std_map_empty_cca1c725();
t_37 = k_std_map_get_or_e41e729c_u(t_33, t_34, t_35, t_36);
t_38 = t_18.f_0.clone();
t_39 = k_std_map_insert_7a9d6b06_u(t_32, t_37, t_38, t_18);
t_40 = k_std_map_insert_f262bfb6_u(t_29, t_30, t_31, t_39);
t_41 = t_17.f_8.clone();
t_42 = t_17.f_9.clone();
t_43 = t_17.f_10.clone();
t_17 = Tstrata_types_TenantState { f_0: t_22, f_1: t_23, f_2: t_24, f_3: t_25, f_4: t_26, f_5: t_27, f_6: t_28, f_7: t_40, f_8: t_41, f_9: t_42, f_10: t_43 };
t_19 = (t_19).wrapping_add(1u64);
}
r_313 = t_17;
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_44 = __f0.clone();
v_45 = __f1.clone();
v_46 = __f2.clone();
t_50 = { let __c0 = v_45; let __c1 = v_46; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_storage_api_partial_state_54a8de21_l_47(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_51 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_52 = cp_1.f_7.clone();
t_53 = k_std_map_get_c0f25c9a_u(t_51, t_52, v_44);
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_55 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_54 = __f0.clone();
r_55 = k_std_map_values_f3310c06(v_54);
}
_ => {
__nm_trap();
}
}
}
t_56 = k_std_array_filter_7cea53a3_u(t_50, r_55);
t_57 = t_6;
t_59 = 0u64;
t_60 = (t_56.len() as u64);
'l_L_61: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = t_56[__nm_ix(t_59)].clone();
t_62 = t_57.f_0.clone();
t_63 = t_57.f_1.clone();
t_64 = t_57.f_2.clone();
t_65 = t_57.f_3.clone();
t_66 = t_57.f_4.clone();
t_67 = t_57.f_5.clone();
t_68 = t_57.f_6.clone();
t_69 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_70 = t_57.f_7.clone();
t_71 = t_58.f_1.clone();
t_72 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_73 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_74 = t_57.f_7.clone();
t_75 = t_58.f_1.clone();
t_76 = k_std_map_empty_cca1c725();
t_77 = k_std_map_get_or_e41e729c_u(t_73, t_74, t_75, t_76);
t_78 = t_58.f_0.clone();
t_79 = k_std_map_insert_7a9d6b06_u(t_72, t_77, t_78, t_58);
t_80 = k_std_map_insert_f262bfb6_u(t_69, t_70, t_71, t_79);
t_81 = t_57.f_8.clone();
t_82 = t_57.f_9.clone();
t_83 = t_57.f_10.clone();
t_57 = Tstrata_types_TenantState { f_0: t_62, f_1: t_63, f_2: t_64, f_3: t_65, f_4: t_66, f_5: t_67, f_6: t_68, f_7: t_80, f_8: t_81, f_9: t_82, f_10: t_83 };
t_59 = (t_59).wrapping_add(1u64);
}
r_313 = t_57;
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_84 = __f0.clone();
t_85 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_86 = cp_1.f_7.clone();
t_87 = k_std_map_get_c0f25c9a_u(t_85, t_86, v_84);
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_89 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_88 = __f0.clone();
r_89 = k_std_map_values_f3310c06(v_88);
}
_ => {
__nm_trap();
}
}
}
t_90 = t_6;
t_92 = 0u64;
t_93 = (r_89.len() as u64);
'l_L_94: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_92) >= (t_93)) as u8)) != 0 {
break 'l_L_94;
} else {
}
t_91 = r_89[__nm_ix(t_92)].clone();
t_95 = t_90.f_0.clone();
t_96 = t_90.f_1.clone();
t_97 = t_90.f_2.clone();
t_98 = t_90.f_3.clone();
t_99 = t_90.f_4.clone();
t_100 = t_90.f_5.clone();
t_101 = t_90.f_6.clone();
t_102 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_103 = t_90.f_7.clone();
t_104 = t_91.f_1.clone();
t_105 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_106 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_107 = t_90.f_7.clone();
t_108 = t_91.f_1.clone();
t_109 = k_std_map_empty_cca1c725();
t_110 = k_std_map_get_or_e41e729c_u(t_106, t_107, t_108, t_109);
t_111 = t_91.f_0.clone();
t_112 = k_std_map_insert_7a9d6b06_u(t_105, t_110, t_111, t_91);
t_113 = k_std_map_insert_f262bfb6_u(t_102, t_103, t_104, t_112);
t_114 = t_90.f_8.clone();
t_115 = t_90.f_9.clone();
t_116 = t_90.f_10.clone();
t_90 = Tstrata_types_TenantState { f_0: t_95, f_1: t_96, f_2: t_97, f_3: t_98, f_4: t_99, f_5: t_100, f_6: t_101, f_7: t_113, f_8: t_114, f_9: t_115, f_10: t_116 };
t_92 = (t_92).wrapping_add(1u64);
}
r_313 = t_90;
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_117 = __f0.clone();
v_118 = __f1.clone();
v_119 = __f2.clone();
t_127 = { let __c0 = v_118; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_storage_api_partial_state_54a8de21_l_120(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_128 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_129 = cp_1.f_7.clone();
t_130 = k_std_map_get_c0f25c9a_u(t_128, t_129, v_117);
{ let __nm_s = t_130;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_132 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_131 = __f0.clone();
r_132 = k_std_map_values_f3310c06(v_131);
}
_ => {
__nm_trap();
}
}
}
x_133 = k_std_array_filter_7cea53a3_u(t_127, r_132);
t_134 = __nm_bofu((((x_133.len() as u64)) as u128));
t_135 = __nm_bofu(((v_119) as u128));
x_136 = k_std_int_min_dc475d91_u(t_134, t_135);
t_137 = Big::S(0i64);
t_138 = __nm_bofu((((x_133.len() as u64)) as u128));
if (((__nm_blt(t_137.clone(), Big::S(0i64))) | (((__nm_blt(x_136.clone(), Big::S(0i64))) | (((__nm_blt(t_138.clone(), t_137.clone())) | (__nm_blt(__nm_bsub(t_138.clone(), t_137.clone()), x_136.clone())))))))) != 0 {
__nm_fail("strata.storage_api.partial_state", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_139 = __nm_arr_slice("strata.storage_api.partial_state", x_133, ((__nm_btos(t_137)) as u64), ((__nm_btos(x_136)) as u64));
t_140 = t_6;
t_142 = 0u64;
t_143 = (t_139.len() as u64);
'l_L_144: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_142) >= (t_143)) as u8)) != 0 {
break 'l_L_144;
} else {
}
t_141 = t_139[__nm_ix(t_142)].clone();
t_145 = t_140.f_0.clone();
t_146 = t_140.f_1.clone();
t_147 = t_140.f_2.clone();
t_148 = t_140.f_3.clone();
t_149 = t_140.f_4.clone();
t_150 = t_140.f_5.clone();
t_151 = t_140.f_6.clone();
t_152 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_153 = t_140.f_7.clone();
t_154 = t_141.f_1.clone();
t_155 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_156 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_157 = t_140.f_7.clone();
t_158 = t_141.f_1.clone();
t_159 = k_std_map_empty_cca1c725();
t_160 = k_std_map_get_or_e41e729c_u(t_156, t_157, t_158, t_159);
t_161 = t_141.f_0.clone();
t_162 = k_std_map_insert_7a9d6b06_u(t_155, t_160, t_161, t_141);
t_163 = k_std_map_insert_f262bfb6_u(t_152, t_153, t_154, t_162);
t_164 = t_140.f_8.clone();
t_165 = t_140.f_9.clone();
t_166 = t_140.f_10.clone();
t_140 = Tstrata_types_TenantState { f_0: t_145, f_1: t_146, f_2: t_147, f_3: t_148, f_4: t_149, f_5: t_150, f_6: t_151, f_7: t_163, f_8: t_164, f_9: t_165, f_10: t_166 };
t_142 = (t_142).wrapping_add(1u64);
}
r_313 = t_140;
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_167 = __f0.clone();
v_168 = __f1.clone();
t_177 = { let __c0 = v_168; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_storage_api_partial_state_54a8de21_l_169(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_178 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_179 = cp_1.f_7.clone();
t_180 = k_std_map_get_c0f25c9a_u(t_178, t_179, v_167);
{ let __nm_s = t_180;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_182 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_181 = __f0.clone();
r_182 = k_std_map_values_f3310c06(v_181);
}
_ => {
__nm_trap();
}
}
}
t_183 = k_std_array_filter_7cea53a3_u(t_177, r_182);
t_184 = t_6;
t_186 = 0u64;
t_187 = (t_183.len() as u64);
'l_L_188: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_186) >= (t_187)) as u8)) != 0 {
break 'l_L_188;
} else {
}
t_185 = t_183[__nm_ix(t_186)].clone();
t_189 = t_184.f_0.clone();
t_190 = t_184.f_1.clone();
t_191 = t_184.f_2.clone();
t_192 = t_184.f_3.clone();
t_193 = t_184.f_4.clone();
t_194 = t_184.f_5.clone();
t_195 = t_184.f_6.clone();
t_196 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_197 = t_184.f_7.clone();
t_198 = t_185.f_1.clone();
t_199 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_200 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_201 = t_184.f_7.clone();
t_202 = t_185.f_1.clone();
t_203 = k_std_map_empty_cca1c725();
t_204 = k_std_map_get_or_e41e729c_u(t_200, t_201, t_202, t_203);
t_205 = t_185.f_0.clone();
t_206 = k_std_map_insert_7a9d6b06_u(t_199, t_204, t_205, t_185);
t_207 = k_std_map_insert_f262bfb6_u(t_196, t_197, t_198, t_206);
t_208 = t_184.f_8.clone();
t_209 = t_184.f_9.clone();
t_210 = t_184.f_10.clone();
t_184 = Tstrata_types_TenantState { f_0: t_189, f_1: t_190, f_2: t_191, f_3: t_192, f_4: t_193, f_5: t_194, f_6: t_195, f_7: t_207, f_8: t_208, f_9: t_209, f_10: t_210 };
t_186 = (t_186).wrapping_add(1u64);
}
r_313 = t_184;
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_211 = __f0.clone();
t_212 = cp_1.f_9.clone();
{ let __nm_s = t_212;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_219 = t_6;
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_213 = __f0.clone();
t_214 = t_6.f_9.clone();
{ let __nm_s = t_214;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_216 = k_strata_kernel_ledger_empty_state_890defb4(0u8);
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_215 = __f0.clone();
r_216 = v_215;
}
_ => {
__nm_trap();
}
}
}
t_217 = k_strata_kernel_ledger_partial_523eab0e_u(v_213, v_211, r_216);
t_218 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C1(t_217)) };
r_219 = Tstrata_types_TenantState { f_9: t_218, ..t_6 };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_219;
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_220 = __f0.clone();
v_221 = __f1.clone();
v_222 = __f2.clone();
v_223 = __f3.clone();
v_224 = __f4.clone();
v_225 = __f5.clone();
v_226 = __f6.clone();
t_227 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_228 = cp_1.f_7.clone();
t_229 = k_std_map_get_c0f25c9a_u(t_227, t_228, v_220);
{ let __nm_s = t_229;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_231 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_230 = __f0.clone();
r_231 = k_std_map_values_f3310c06(v_230);
}
_ => {
__nm_trap();
}
}
}
t_232 = k_strata_kernel_query_plan_index_page_b3ecd293_u(r_231, v_221, v_222, v_223, v_224, v_225, v_226);
t_233 = t_6;
t_235 = 0u64;
t_236 = (t_232.len() as u64);
'l_L_237: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_235) >= (t_236)) as u8)) != 0 {
break 'l_L_237;
} else {
}
t_234 = t_232[__nm_ix(t_235)].clone();
t_238 = t_233.f_0.clone();
t_239 = t_233.f_1.clone();
t_240 = t_233.f_2.clone();
t_241 = t_233.f_3.clone();
t_242 = t_233.f_4.clone();
t_243 = t_233.f_5.clone();
t_244 = t_233.f_6.clone();
t_245 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_246 = t_233.f_7.clone();
t_247 = t_234.f_1.clone();
t_248 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_249 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_250 = t_233.f_7.clone();
t_251 = t_234.f_1.clone();
t_252 = k_std_map_empty_cca1c725();
t_253 = k_std_map_get_or_e41e729c_u(t_249, t_250, t_251, t_252);
t_254 = t_234.f_0.clone();
t_255 = k_std_map_insert_7a9d6b06_u(t_248, t_253, t_254, t_234);
t_256 = k_std_map_insert_f262bfb6_u(t_245, t_246, t_247, t_255);
t_257 = t_233.f_8.clone();
t_258 = t_233.f_9.clone();
t_259 = t_233.f_10.clone();
t_233 = Tstrata_types_TenantState { f_0: t_238, f_1: t_239, f_2: t_240, f_3: t_241, f_4: t_242, f_5: t_243, f_6: t_244, f_7: t_256, f_8: t_257, f_9: t_258, f_10: t_259 };
t_235 = (t_235).wrapping_add(1u64);
}
r_313 = t_233;
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_260 = __f0.clone();
v_261 = __f1.clone();
v_262 = __f2.clone();
v_263 = __f3.clone();
v_264 = __f4.clone();
v_265 = __f5.clone();
v_266 = __f6.clone();
t_267 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_268 = cp_1.f_7.clone();
t_269 = k_std_map_get_c0f25c9a_u(t_267, t_268, v_260);
{ let __nm_s = t_269;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_271 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_270 = __f0.clone();
r_271 = k_std_map_values_f3310c06(v_270);
}
_ => {
__nm_trap();
}
}
}
t_272 = k_strata_kernel_query_plan_pair_page_4a1187d5_u(r_271, v_261, v_262, v_263, v_264, v_265, v_266);
t_273 = t_6;
t_275 = 0u64;
t_276 = (t_272.len() as u64);
'l_L_277: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_275) >= (t_276)) as u8)) != 0 {
break 'l_L_277;
} else {
}
t_274 = t_272[__nm_ix(t_275)].clone();
t_278 = t_273.f_0.clone();
t_279 = t_273.f_1.clone();
t_280 = t_273.f_2.clone();
t_281 = t_273.f_3.clone();
t_282 = t_273.f_4.clone();
t_283 = t_273.f_5.clone();
t_284 = t_273.f_6.clone();
t_285 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_286 = t_273.f_7.clone();
t_287 = t_274.f_1.clone();
t_288 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_289 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_290 = t_273.f_7.clone();
t_291 = t_274.f_1.clone();
t_292 = k_std_map_empty_cca1c725();
t_293 = k_std_map_get_or_e41e729c_u(t_289, t_290, t_291, t_292);
t_294 = t_274.f_0.clone();
t_295 = k_std_map_insert_7a9d6b06_u(t_288, t_293, t_294, t_274);
t_296 = k_std_map_insert_f262bfb6_u(t_285, t_286, t_287, t_295);
t_297 = t_273.f_8.clone();
t_298 = t_273.f_9.clone();
t_299 = t_273.f_10.clone();
t_273 = Tstrata_types_TenantState { f_0: t_278, f_1: t_279, f_2: t_280, f_3: t_281, f_4: t_282, f_5: t_283, f_6: t_284, f_7: t_296, f_8: t_297, f_9: t_298, f_10: t_299 };
t_275 = (t_275).wrapping_add(1u64);
}
r_313 = t_273;
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_300 = __f0.clone();
t_301 = cp_1.f_10.clone();
{ let __nm_s = t_301;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_304 = Tstd_Option_987ee14d { v: Arc::new(__nm_Tstd_Option_987ee14d::C0) };
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_302 = __f0.clone();
t_303 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_304 = k_std_map_get_38819e79_u(t_303, v_302, v_300.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_304;
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_312 = t_6;
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_305 = __f0.clone();
t_306 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_307 = t_6.f_10.clone();
{ let __nm_s = t_307;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_309 = k_std_map_empty_6e90bdda();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_308 = __f0.clone();
r_309 = v_308;
}
_ => {
__nm_trap();
}
}
}
t_310 = k_std_map_insert_cbc07ee3_u(t_306, r_309, v_300, v_305);
t_311 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(t_310)) };
r_312 = Tstrata_types_TenantState { f_10: t_311, ..t_6 };
}
_ => {
__nm_trap();
}
}
}
r_313 = r_312;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_313;
t_8 = (t_8).wrapping_add(1u64);
}
x_314 = t_6;
t_315 = cp_1.f_0.clone();
t_316 = x_314.f_0.clone();
t_317 = x_314.f_1.clone();
t_318 = x_314.f_2.clone();
t_319 = x_314.f_3.clone();
t_320 = x_314.f_4.clone();
t_321 = x_314.f_5.clone();
t_322 = x_314.f_6.clone();
t_323 = x_314.f_7.clone();
t_324 = x_314.f_8.clone();
t_325 = x_314.f_9.clone();
t_326 = k_strata_kernel_ledger_tidy_state_f7aadfe2(t_325);
t_327 = x_314.f_10.clone();
t_328 = Tstrata_types_TenantState { f_0: t_316, f_1: t_317, f_2: t_318, f_3: t_319, f_4: t_320, f_5: t_321, f_6: t_322, f_7: t_323, f_8: t_324, f_9: t_326, f_10: t_327 };
t_329 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_328)) };
t_330 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_331 = k_std_set_of_array_e6506419_u(t_330, a0);
t_332 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_331)) };
return Tstrata_types_State { f_0: t_315, f_1: t_329, f_2: t_332 };
}

pub fn k_strata_storage_api_partial_state_54a8de21_l_120(mut cp_121: Tstd_Option_9c2dd50d, mut a0: Tstrata_types_Record) -> u8 {
let mut v_122: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_123: u64 = 0u64;
let mut t_124: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_125: u64 = 0u64;
let mut r_126: u8 = 0u8;
{ let __nm_s = cp_121;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_126 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_122 = __f0.clone();
t_123 = v_122.f_0.clone();
t_124 = a0.f_0.clone();
t_125 = t_124.f_0.clone();
r_126 = (((t_123) < (t_125)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_126;
}

pub fn k_strata_storage_api_partial_state_54a8de21_l_169(mut cp_175: Tstd_Map_53439446, mut a0: Tstrata_types_Record) -> u8 {
let mut t_174: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_176: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_174 = { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_storage_api_partial_state_54a8de21_l_170(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_176 = k_std_map_entries_53c3aff2(cp_175);
return k_std_array_all_ed145705_u(t_174, t_176);
}

pub fn k_strata_storage_api_partial_state_54a8de21_l_170(mut cp_171: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_172: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_173: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_172 = a0.f_0.clone();
t_173 = a0.f_1.clone();
return k_strata_storage_api_field_matches_ee2a27ac_u(cp_171, t_172, t_173);
}

pub fn k_strata_storage_api_partial_state_54a8de21_l_47(mut cp_48: Tstrata_types_FieldId, mut cp_49: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
return k_strata_storage_api_field_matches_ee2a27ac_u(a0, cp_48, cp_49);
}

pub fn k_strata_storage_api_partial_state_54a8de21_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_types_StateNeed>>) -> Tstrata_types_State {
let mut t_0: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_1: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_2: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut x_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_5: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut v_9: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_10: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_11: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut r_14: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_16: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_25: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_26: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_27: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_28: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_31: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_32: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_34: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_35: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_36: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_37: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_38: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_39: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_40: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_41: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_42: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_43: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_44: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_48: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_49: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_50: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_51: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_52: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_53: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_54: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_55: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_56: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_57: u64 = 0u64;
let mut t_58: u64 = 0u64;
let mut t_60: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_63: u64 = 0u64;
let mut t_64: u64 = 0u64;
let mut t_65: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_66: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_68: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_70: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_71: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_72: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_74: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_75: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_76: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_77: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_78: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_79: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_80: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_81: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_82: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_83: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_84: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_85: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_86: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_87: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_88: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_89: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_90: u64 = 0u64;
let mut t_91: u64 = 0u64;
let mut t_93: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_96: u64 = 0u64;
let mut t_97: u64 = 0u64;
let mut t_98: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_99: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_101: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_102: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_103: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_104: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_105: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_106: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_107: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_108: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_109: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_110: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_111: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_112: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_113: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_114: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_115: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_116: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_117: u32 = 0u32;
let mut t_125: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_126: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_127: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_128: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_129: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_130: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut x_131: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_132: Big = Big::default();
let mut t_133: Big = Big::default();
let mut x_134: Big = Big::default();
let mut t_135: Big = Big::default();
let mut t_136: Big = Big::default();
let mut t_137: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_138: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_139: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_140: u64 = 0u64;
let mut t_141: u64 = 0u64;
let mut t_143: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_146: u64 = 0u64;
let mut t_147: u64 = 0u64;
let mut t_148: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_149: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_150: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_151: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_152: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_153: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_154: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_155: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_156: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_157: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_158: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_159: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_160: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_161: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_162: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_163: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_164: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_165: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_166: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_175: Arc<dyn Fn(Tstrata_types_Record) -> u8> = (Arc::new(|_p0: Tstrata_types_Record| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>);
let mut t_176: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_177: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_178: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_179: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_180: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_181: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_182: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_183: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_184: u64 = 0u64;
let mut t_185: u64 = 0u64;
let mut t_187: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_190: u64 = 0u64;
let mut t_191: u64 = 0u64;
let mut t_192: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_193: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_194: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_195: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_196: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_197: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_198: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_199: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_200: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_201: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_202: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_203: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_204: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_205: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_206: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_207: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_208: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_209: Tstrata_types_LedgerNeed = Tstrata_types_LedgerNeed::__nm_zero();
let mut t_210: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_211: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_212: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut v_213: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut r_214: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_215: Tstrata_types_LedgerState = Tstrata_types_LedgerState::__nm_zero();
let mut t_216: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut r_217: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_218: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_219: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_220: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_221: Tstrata_types_IndexBound = Tstrata_types_IndexBound::__nm_zero();
let mut v_222: u8 = 0u8;
let mut v_223: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_224: u32 = 0u32;
let mut t_225: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_226: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_227: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_228: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_229: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_230: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_231: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_232: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_233: u64 = 0u64;
let mut t_234: u64 = 0u64;
let mut t_236: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_237: Arc<str> = Arc::<str>::from("");
let mut t_238: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_239: u64 = 0u64;
let mut t_240: u64 = 0u64;
let mut t_241: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_242: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_243: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_244: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_245: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_246: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_247: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_248: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_249: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_250: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_251: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_252: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_253: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_254: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_255: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_256: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_257: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_258: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_259: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_260: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_261: Arc<str> = Arc::<str>::from("");
let mut v_262: u8 = 0u8;
let mut v_263: Tstd_Option_7793767e = Tstd_Option_7793767e::__nm_zero();
let mut v_264: u32 = 0u32;
let mut t_265: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_266: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_267: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_268: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_269: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_270: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_271: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_272: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_273: u64 = 0u64;
let mut t_274: u64 = 0u64;
let mut t_276: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_277: Arc<str> = Arc::<str>::from("");
let mut t_278: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_279: u64 = 0u64;
let mut t_280: u64 = 0u64;
let mut t_281: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_282: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_283: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_284: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_285: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_286: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_287: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_288: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_289: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_290: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_291: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_292: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_293: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_294: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_295: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_296: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_297: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_300: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_301: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_302: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut v_303: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_304: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_305: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_306: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut r_307: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_308: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_309: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut r_310: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_311: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_312: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_313: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_314: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_315: Arc<str> = Arc::<str>::from("");
let mut t_316: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_317: u64 = 0u64;
let mut t_318: u64 = 0u64;
let mut t_319: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_320: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_321: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_322: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut t_323: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_324: Tstd_Option_7f437f1b = Tstd_Option_7f437f1b::__nm_zero();
let mut t_325: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut t_326: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_327: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_328: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_329: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_330: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
t_0 = k_std_map_empty_9d4dbf2a();
t_1 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) };
t_2 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) };
x_3 = Tstrata_types_TenantState { f_7: t_0, f_9: t_1, f_10: t_2, ..a0.clone() };
t_4 = x_3;
t_6 = 0u64;
t_7 = (a1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a1[__nm_ix(t_6)].clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_StateNeed::C0(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
t_11 = k_strata_kernel_state_TenantState_record_0f3416b9_u(a0.clone(), v_9, v_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_14 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_12 = __f0.clone();
t_13 = Arc::new(Vec::<Tstrata_types_Record>::new());
r_14 = { let mut __t = t_13; let __v = v_12; __nm_push("strata.storage_api.partial_state", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_15 = t_4;
t_17 = 0u64;
t_18 = (r_14.len() as u64);
'l_L_19: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = r_14[__nm_ix(t_17)].clone();
t_20 = t_15.f_0.clone();
t_21 = t_15.f_1.clone();
t_22 = t_15.f_2.clone();
t_23 = t_15.f_3.clone();
t_24 = t_15.f_4.clone();
t_25 = t_15.f_5.clone();
t_26 = t_15.f_6.clone();
t_27 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_28 = t_15.f_7.clone();
t_29 = t_16.f_1.clone();
t_30 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_31 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_32 = t_15.f_7.clone();
t_33 = t_16.f_1.clone();
t_34 = k_std_map_empty_cca1c725();
t_35 = k_std_map_get_or_e41e729c_u(t_31, t_32, t_33, t_34);
t_36 = t_16.f_0.clone();
t_37 = k_std_map_insert_7a9d6b06_u(t_30, t_35, t_36, t_16);
t_38 = k_std_map_insert_f262bfb6_u(t_27, t_28, t_29, t_37);
t_39 = t_15.f_8.clone();
t_40 = t_15.f_9.clone();
t_41 = t_15.f_10.clone();
t_15 = Tstrata_types_TenantState { f_0: t_20, f_1: t_21, f_2: t_22, f_3: t_23, f_4: t_24, f_5: t_25, f_6: t_26, f_7: t_38, f_8: t_39, f_9: t_40, f_10: t_41 };
t_17 = (t_17).wrapping_add(1u64);
}
r_311 = t_15;
}
__nm_Tstrata_types_StateNeed::C1(__f0, __f1, __f2) => {
v_42 = __f0.clone();
v_43 = __f1.clone();
v_44 = __f2.clone();
t_48 = { let __c0 = v_43; let __c1 = v_44; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_storage_api_partial_state_54a8de21_u_l_45(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_49 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_50 = a0.f_7.clone();
t_51 = k_std_map_get_c0f25c9a_u(t_49, t_50, v_42);
{ let __nm_s = t_51;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_53 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_52 = __f0.clone();
r_53 = k_std_map_values_f3310c06(v_52);
}
_ => {
__nm_trap();
}
}
}
t_54 = k_std_array_filter_7cea53a3_u(t_48, r_53);
t_55 = t_4;
t_57 = 0u64;
t_58 = (t_54.len() as u64);
'l_L_59: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = t_54[__nm_ix(t_57)].clone();
t_60 = t_55.f_0.clone();
t_61 = t_55.f_1.clone();
t_62 = t_55.f_2.clone();
t_63 = t_55.f_3.clone();
t_64 = t_55.f_4.clone();
t_65 = t_55.f_5.clone();
t_66 = t_55.f_6.clone();
t_67 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_68 = t_55.f_7.clone();
t_69 = t_56.f_1.clone();
t_70 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_71 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_72 = t_55.f_7.clone();
t_73 = t_56.f_1.clone();
t_74 = k_std_map_empty_cca1c725();
t_75 = k_std_map_get_or_e41e729c_u(t_71, t_72, t_73, t_74);
t_76 = t_56.f_0.clone();
t_77 = k_std_map_insert_7a9d6b06_u(t_70, t_75, t_76, t_56);
t_78 = k_std_map_insert_f262bfb6_u(t_67, t_68, t_69, t_77);
t_79 = t_55.f_8.clone();
t_80 = t_55.f_9.clone();
t_81 = t_55.f_10.clone();
t_55 = Tstrata_types_TenantState { f_0: t_60, f_1: t_61, f_2: t_62, f_3: t_63, f_4: t_64, f_5: t_65, f_6: t_66, f_7: t_78, f_8: t_79, f_9: t_80, f_10: t_81 };
t_57 = (t_57).wrapping_add(1u64);
}
r_311 = t_55;
}
__nm_Tstrata_types_StateNeed::C2(__f0) => {
v_82 = __f0.clone();
t_83 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_84 = a0.f_7.clone();
t_85 = k_std_map_get_c0f25c9a_u(t_83, t_84, v_82);
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_87 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_86 = __f0.clone();
r_87 = k_std_map_values_f3310c06(v_86);
}
_ => {
__nm_trap();
}
}
}
t_88 = t_4;
t_90 = 0u64;
t_91 = (r_87.len() as u64);
'l_L_92: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_90) >= (t_91)) as u8)) != 0 {
break 'l_L_92;
} else {
}
t_89 = r_87[__nm_ix(t_90)].clone();
t_93 = t_88.f_0.clone();
t_94 = t_88.f_1.clone();
t_95 = t_88.f_2.clone();
t_96 = t_88.f_3.clone();
t_97 = t_88.f_4.clone();
t_98 = t_88.f_5.clone();
t_99 = t_88.f_6.clone();
t_100 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_101 = t_88.f_7.clone();
t_102 = t_89.f_1.clone();
t_103 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_104 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_105 = t_88.f_7.clone();
t_106 = t_89.f_1.clone();
t_107 = k_std_map_empty_cca1c725();
t_108 = k_std_map_get_or_e41e729c_u(t_104, t_105, t_106, t_107);
t_109 = t_89.f_0.clone();
t_110 = k_std_map_insert_7a9d6b06_u(t_103, t_108, t_109, t_89);
t_111 = k_std_map_insert_f262bfb6_u(t_100, t_101, t_102, t_110);
t_112 = t_88.f_8.clone();
t_113 = t_88.f_9.clone();
t_114 = t_88.f_10.clone();
t_88 = Tstrata_types_TenantState { f_0: t_93, f_1: t_94, f_2: t_95, f_3: t_96, f_4: t_97, f_5: t_98, f_6: t_99, f_7: t_111, f_8: t_112, f_9: t_113, f_10: t_114 };
t_90 = (t_90).wrapping_add(1u64);
}
r_311 = t_88;
}
__nm_Tstrata_types_StateNeed::C3(__f0, __f1, __f2) => {
v_115 = __f0.clone();
v_116 = __f1.clone();
v_117 = __f2.clone();
t_125 = { let __c0 = v_116; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_storage_api_partial_state_54a8de21_u_l_118(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_126 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_127 = a0.f_7.clone();
t_128 = k_std_map_get_c0f25c9a_u(t_126, t_127, v_115);
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_130 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_129 = __f0.clone();
r_130 = k_std_map_values_f3310c06(v_129);
}
_ => {
__nm_trap();
}
}
}
x_131 = k_std_array_filter_7cea53a3_u(t_125, r_130);
t_132 = __nm_bofu((((x_131.len() as u64)) as u128));
t_133 = __nm_bofu(((v_117) as u128));
x_134 = k_std_int_min_dc475d91_u(t_132, t_133);
t_135 = Big::S(0i64);
t_136 = __nm_bofu((((x_131.len() as u64)) as u128));
if (((__nm_blt(t_135.clone(), Big::S(0i64))) | (((__nm_blt(x_134.clone(), Big::S(0i64))) | (((__nm_blt(t_136.clone(), t_135.clone())) | (__nm_blt(__nm_bsub(t_136.clone(), t_135.clone()), x_134.clone())))))))) != 0 {
__nm_fail("strata.storage_api.partial_state", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_137 = __nm_arr_slice("strata.storage_api.partial_state", x_131, ((__nm_btos(t_135)) as u64), ((__nm_btos(x_134)) as u64));
t_138 = t_4;
t_140 = 0u64;
t_141 = (t_137.len() as u64);
'l_L_142: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_140) >= (t_141)) as u8)) != 0 {
break 'l_L_142;
} else {
}
t_139 = t_137[__nm_ix(t_140)].clone();
t_143 = t_138.f_0.clone();
t_144 = t_138.f_1.clone();
t_145 = t_138.f_2.clone();
t_146 = t_138.f_3.clone();
t_147 = t_138.f_4.clone();
t_148 = t_138.f_5.clone();
t_149 = t_138.f_6.clone();
t_150 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_151 = t_138.f_7.clone();
t_152 = t_139.f_1.clone();
t_153 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_154 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_155 = t_138.f_7.clone();
t_156 = t_139.f_1.clone();
t_157 = k_std_map_empty_cca1c725();
t_158 = k_std_map_get_or_e41e729c_u(t_154, t_155, t_156, t_157);
t_159 = t_139.f_0.clone();
t_160 = k_std_map_insert_7a9d6b06_u(t_153, t_158, t_159, t_139);
t_161 = k_std_map_insert_f262bfb6_u(t_150, t_151, t_152, t_160);
t_162 = t_138.f_8.clone();
t_163 = t_138.f_9.clone();
t_164 = t_138.f_10.clone();
t_138 = Tstrata_types_TenantState { f_0: t_143, f_1: t_144, f_2: t_145, f_3: t_146, f_4: t_147, f_5: t_148, f_6: t_149, f_7: t_161, f_8: t_162, f_9: t_163, f_10: t_164 };
t_140 = (t_140).wrapping_add(1u64);
}
r_311 = t_138;
}
__nm_Tstrata_types_StateNeed::C4(__f0, __f1) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
t_175 = { let __c0 = v_166; (Arc::new(move |_a0: Tstrata_types_Record| -> u8 { k_strata_storage_api_partial_state_54a8de21_u_l_167(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> u8>) };
t_176 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_177 = a0.f_7.clone();
t_178 = k_std_map_get_c0f25c9a_u(t_176, t_177, v_165);
{ let __nm_s = t_178;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_180 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_179 = __f0.clone();
r_180 = k_std_map_values_f3310c06(v_179);
}
_ => {
__nm_trap();
}
}
}
t_181 = k_std_array_filter_7cea53a3_u(t_175, r_180);
t_182 = t_4;
t_184 = 0u64;
t_185 = (t_181.len() as u64);
'l_L_186: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_184) >= (t_185)) as u8)) != 0 {
break 'l_L_186;
} else {
}
t_183 = t_181[__nm_ix(t_184)].clone();
t_187 = t_182.f_0.clone();
t_188 = t_182.f_1.clone();
t_189 = t_182.f_2.clone();
t_190 = t_182.f_3.clone();
t_191 = t_182.f_4.clone();
t_192 = t_182.f_5.clone();
t_193 = t_182.f_6.clone();
t_194 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_195 = t_182.f_7.clone();
t_196 = t_183.f_1.clone();
t_197 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_198 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_199 = t_182.f_7.clone();
t_200 = t_183.f_1.clone();
t_201 = k_std_map_empty_cca1c725();
t_202 = k_std_map_get_or_e41e729c_u(t_198, t_199, t_200, t_201);
t_203 = t_183.f_0.clone();
t_204 = k_std_map_insert_7a9d6b06_u(t_197, t_202, t_203, t_183);
t_205 = k_std_map_insert_f262bfb6_u(t_194, t_195, t_196, t_204);
t_206 = t_182.f_8.clone();
t_207 = t_182.f_9.clone();
t_208 = t_182.f_10.clone();
t_182 = Tstrata_types_TenantState { f_0: t_187, f_1: t_188, f_2: t_189, f_3: t_190, f_4: t_191, f_5: t_192, f_6: t_193, f_7: t_205, f_8: t_206, f_9: t_207, f_10: t_208 };
t_184 = (t_184).wrapping_add(1u64);
}
r_311 = t_182;
}
__nm_Tstrata_types_StateNeed::C5(__f0) => {
v_209 = __f0.clone();
t_210 = a0.f_9.clone();
{ let __nm_s = t_210;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_217 = t_4;
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_211 = __f0.clone();
t_212 = t_4.f_9.clone();
{ let __nm_s = t_212;
match &*__nm_s.v {
__nm_Tstd_Option_7f437f1b::C0 => {
r_214 = k_strata_kernel_ledger_empty_state_890defb4(0u8);
}
__nm_Tstd_Option_7f437f1b::C1(__f0) => {
v_213 = __f0.clone();
r_214 = v_213;
}
_ => {
__nm_trap();
}
}
}
t_215 = k_strata_kernel_ledger_partial_523eab0e_u(v_211, v_209, r_214);
t_216 = Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C1(t_215)) };
r_217 = Tstrata_types_TenantState { f_9: t_216, ..t_4 };
}
_ => {
__nm_trap();
}
}
}
r_311 = r_217;
}
__nm_Tstrata_types_StateNeed::C6(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_218 = __f0.clone();
v_219 = __f1.clone();
v_220 = __f2.clone();
v_221 = __f3.clone();
v_222 = __f4.clone();
v_223 = __f5.clone();
v_224 = __f6.clone();
t_225 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_226 = a0.f_7.clone();
t_227 = k_std_map_get_c0f25c9a_u(t_225, t_226, v_218);
{ let __nm_s = t_227;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_229 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_228 = __f0.clone();
r_229 = k_std_map_values_f3310c06(v_228);
}
_ => {
__nm_trap();
}
}
}
t_230 = k_strata_kernel_query_plan_index_page_b3ecd293_u(r_229, v_219, v_220, v_221, v_222, v_223, v_224);
t_231 = t_4;
t_233 = 0u64;
t_234 = (t_230.len() as u64);
'l_L_235: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_233) >= (t_234)) as u8)) != 0 {
break 'l_L_235;
} else {
}
t_232 = t_230[__nm_ix(t_233)].clone();
t_236 = t_231.f_0.clone();
t_237 = t_231.f_1.clone();
t_238 = t_231.f_2.clone();
t_239 = t_231.f_3.clone();
t_240 = t_231.f_4.clone();
t_241 = t_231.f_5.clone();
t_242 = t_231.f_6.clone();
t_243 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_244 = t_231.f_7.clone();
t_245 = t_232.f_1.clone();
t_246 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_247 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_248 = t_231.f_7.clone();
t_249 = t_232.f_1.clone();
t_250 = k_std_map_empty_cca1c725();
t_251 = k_std_map_get_or_e41e729c_u(t_247, t_248, t_249, t_250);
t_252 = t_232.f_0.clone();
t_253 = k_std_map_insert_7a9d6b06_u(t_246, t_251, t_252, t_232);
t_254 = k_std_map_insert_f262bfb6_u(t_243, t_244, t_245, t_253);
t_255 = t_231.f_8.clone();
t_256 = t_231.f_9.clone();
t_257 = t_231.f_10.clone();
t_231 = Tstrata_types_TenantState { f_0: t_236, f_1: t_237, f_2: t_238, f_3: t_239, f_4: t_240, f_5: t_241, f_6: t_242, f_7: t_254, f_8: t_255, f_9: t_256, f_10: t_257 };
t_233 = (t_233).wrapping_add(1u64);
}
r_311 = t_231;
}
__nm_Tstrata_types_StateNeed::C7(__f0, __f1, __f2, __f3, __f4, __f5, __f6) => {
v_258 = __f0.clone();
v_259 = __f1.clone();
v_260 = __f2.clone();
v_261 = __f3.clone();
v_262 = __f4.clone();
v_263 = __f5.clone();
v_264 = __f6.clone();
t_265 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_266 = a0.f_7.clone();
t_267 = k_std_map_get_c0f25c9a_u(t_265, t_266, v_258);
{ let __nm_s = t_267;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_269 = Arc::new(Vec::<Tstrata_types_Record>::new());
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_268 = __f0.clone();
r_269 = k_std_map_values_f3310c06(v_268);
}
_ => {
__nm_trap();
}
}
}
t_270 = k_strata_kernel_query_plan_pair_page_4a1187d5_u(r_269, v_259, v_260, v_261, v_262, v_263, v_264);
t_271 = t_4;
t_273 = 0u64;
t_274 = (t_270.len() as u64);
'l_L_275: loop {
__nm_tick("strata.storage_api.partial_state");
if ((((t_273) >= (t_274)) as u8)) != 0 {
break 'l_L_275;
} else {
}
t_272 = t_270[__nm_ix(t_273)].clone();
t_276 = t_271.f_0.clone();
t_277 = t_271.f_1.clone();
t_278 = t_271.f_2.clone();
t_279 = t_271.f_3.clone();
t_280 = t_271.f_4.clone();
t_281 = t_271.f_5.clone();
t_282 = t_271.f_6.clone();
t_283 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_284 = t_271.f_7.clone();
t_285 = t_272.f_1.clone();
t_286 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_287 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_288 = t_271.f_7.clone();
t_289 = t_272.f_1.clone();
t_290 = k_std_map_empty_cca1c725();
t_291 = k_std_map_get_or_e41e729c_u(t_287, t_288, t_289, t_290);
t_292 = t_272.f_0.clone();
t_293 = k_std_map_insert_7a9d6b06_u(t_286, t_291, t_292, t_272);
t_294 = k_std_map_insert_f262bfb6_u(t_283, t_284, t_285, t_293);
t_295 = t_271.f_8.clone();
t_296 = t_271.f_9.clone();
t_297 = t_271.f_10.clone();
t_271 = Tstrata_types_TenantState { f_0: t_276, f_1: t_277, f_2: t_278, f_3: t_279, f_4: t_280, f_5: t_281, f_6: t_282, f_7: t_294, f_8: t_295, f_9: t_296, f_10: t_297 };
t_273 = (t_273).wrapping_add(1u64);
}
r_311 = t_271;
}
__nm_Tstrata_types_StateNeed::C8(__f0) => {
v_298 = __f0.clone();
t_299 = a0.f_10.clone();
{ let __nm_s = t_299;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_302 = Tstd_Option_987ee14d { v: Arc::new(__nm_Tstd_Option_987ee14d::C0) };
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_300 = __f0.clone();
t_301 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_302 = k_std_map_get_38819e79_u(t_301, v_300, v_298.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_302;
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_310 = t_4;
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_303 = __f0.clone();
t_304 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_305 = t_4.f_10.clone();
{ let __nm_s = t_305;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_307 = k_std_map_empty_6e90bdda();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_306 = __f0.clone();
r_307 = v_306;
}
_ => {
__nm_trap();
}
}
}
t_308 = k_std_map_insert_cbc07ee3_u(t_304, r_307, v_298, v_303);
t_309 = Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C1(t_308)) };
r_310 = Tstrata_types_TenantState { f_10: t_309, ..t_4 };
}
_ => {
__nm_trap();
}
}
}
r_311 = r_310;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_311;
t_6 = (t_6).wrapping_add(1u64);
}
x_312 = t_4;
t_313 = a0.f_0.clone();
t_314 = x_312.f_0.clone();
t_315 = x_312.f_1.clone();
t_316 = x_312.f_2.clone();
t_317 = x_312.f_3.clone();
t_318 = x_312.f_4.clone();
t_319 = x_312.f_5.clone();
t_320 = x_312.f_6.clone();
t_321 = x_312.f_7.clone();
t_322 = x_312.f_8.clone();
t_323 = x_312.f_9.clone();
t_324 = k_strata_kernel_ledger_tidy_state_f7aadfe2(t_323);
t_325 = x_312.f_10.clone();
t_326 = Tstrata_types_TenantState { f_0: t_314, f_1: t_315, f_2: t_316, f_3: t_317, f_4: t_318, f_5: t_319, f_6: t_320, f_7: t_321, f_8: t_322, f_9: t_324, f_10: t_325 };
t_327 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_326)) };
t_328 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_329 = k_std_set_of_array_e6506419_u(t_328, a1);
t_330 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_329)) };
return Tstrata_types_State { f_0: t_313, f_1: t_327, f_2: t_330 };
}

pub fn k_strata_storage_api_partial_state_54a8de21_u_l_118(mut cp_119: Tstd_Option_9c2dd50d, mut a0: Tstrata_types_Record) -> u8 {
let mut v_120: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_121: u64 = 0u64;
let mut t_122: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_123: u64 = 0u64;
let mut r_124: u8 = 0u8;
{ let __nm_s = cp_119;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_124 = 1u8;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_120 = __f0.clone();
t_121 = v_120.f_0.clone();
t_122 = a0.f_0.clone();
t_123 = t_122.f_0.clone();
r_124 = (((t_121) < (t_123)) as u8);
}
_ => {
__nm_trap();
}
}
}
return r_124;
}

pub fn k_strata_storage_api_partial_state_54a8de21_u_l_167(mut cp_173: Tstd_Map_53439446, mut a0: Tstrata_types_Record) -> u8 {
let mut t_172: Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_dbd99d95| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>);
let mut t_174: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
t_172 = { let __c0 = a0; (Arc::new(move |_a0: Tstd_Tuple2_dbd99d95| -> u8 { k_strata_storage_api_partial_state_54a8de21_u_l_168(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_dbd99d95) -> u8>) };
t_174 = k_std_map_entries_53c3aff2(cp_173);
return k_std_array_all_ed145705_u(t_172, t_174);
}

pub fn k_strata_storage_api_partial_state_54a8de21_u_l_168(mut cp_169: Tstrata_types_Record, mut a0: Tstd_Tuple2_dbd99d95) -> u8 {
let mut t_170: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_171: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_170 = a0.f_0.clone();
t_171 = a0.f_1.clone();
return k_strata_storage_api_field_matches_ee2a27ac_u(cp_169, t_170, t_171);
}

pub fn k_strata_storage_api_partial_state_54a8de21_u_l_45(mut cp_46: Tstrata_types_FieldId, mut cp_47: Tstrata_types_Value, mut a0: Tstrata_types_Record) -> u8 {
return k_strata_storage_api_field_matches_ee2a27ac_u(a0, cp_46, cp_47);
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

pub fn k_strata_storage_api_resident_invalidated__79b35f85(mut a0: Tstrata_types_StateDelta) -> Tstrata_storage_api_resident_Invalidated {
let mut t_17: Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8> = (Arc::new(|_p0: Tstrata_types_DeltaOp| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>);
let mut t_18: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut x_19: u8 = 0u8;
let mut t_20: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_21: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_22: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut t_23: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut v_27: Arc<str> = Arc::<str>::from("");
let mut v_28: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_30: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_31: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_34: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_37: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_38: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_40: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_43: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_44: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_45: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut v_46: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_47: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_48: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_49: Arc<str> = Arc::<str>::from("");
let mut v_50: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_51: u64 = 0u64;
let mut v_52: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_53: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_54: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut x_55: Tstd_Set_b3bc1daf = Tstd_Set_b3bc1daf::__nm_zero();
let mut r_56: Tstrata_storage_api_resident_Invalidated = Tstrata_storage_api_resident_Invalidated::__nm_zero();
t_17 = { (Arc::new(move |_a0: Tstrata_types_DeltaOp| -> u8 { k_strata_storage_api_resident_invalidated__79b35f85_l_0(_a0) }) as Arc<dyn Fn(Tstrata_types_DeltaOp) -> u8>) };
t_18 = a0.f_5.clone();
x_19 = k_std_array_any_69b704ff_u(t_17, t_18);
t_20 = a0.f_5.clone();
t_21 = k_std_set_empty_550011d9();
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.storage_api.resident.invalidated_by");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_27 = __f0.clone();
r_54 = t_22;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_28 = __f0.clone();
r_54 = t_22;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_29 = __f0.clone();
v_30 = __f1.clone();
r_54 = t_22;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_31 = __f0.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_33 = k_std_Tuple2_cmp_5f72b2af(t_32);
t_34 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_35 = (&*(t_33))(t_34);
t_36 = v_31.f_1.clone();
t_37 = v_31.f_0.clone();
t_38 = Tstd_Tuple2_da862ef4 { f_0: t_36, f_1: t_37 };
r_54 = k_std_set_insert_98c9aa16_u(t_35, t_22, t_38);
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_39 = __f0.clone();
v_40 = __f1.clone();
t_41 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_42 = k_std_Tuple2_cmp_5f72b2af(t_41);
t_43 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_44 = (&*(t_42))(t_43);
t_45 = Tstd_Tuple2_da862ef4 { f_0: v_39, f_1: v_40 };
r_54 = k_std_set_insert_98c9aa16_u(t_44, t_22, t_45);
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_46 = __f0.clone();
r_54 = t_22;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_47 = __f0.clone();
v_48 = __f1.clone();
v_49 = __f2.clone();
r_54 = t_22;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_50 = __f0.clone();
v_51 = __f1.clone();
r_54 = t_22;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_52 = __f0.clone();
r_54 = t_22;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_53 = __f0.clone();
r_54 = t_22;
}
_ => {
__nm_trap();
}
}
}
t_22 = r_54;
t_24 = (t_24).wrapping_add(1u64);
}
x_55 = t_22;
if (x_19) != 0 {
r_56 = Tstrata_storage_api_resident_Invalidated { v: Arc::new(__nm_Tstrata_storage_api_resident_Invalidated::C0) };
} else {
r_56 = Tstrata_storage_api_resident_Invalidated { v: Arc::new(__nm_Tstrata_storage_api_resident_Invalidated::C1(x_55)) };
}
return r_56;
}

pub fn k_strata_storage_api_resident_invalidated__79b35f85_l_0(mut a0: Tstrata_types_DeltaOp) -> u8 {
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_4: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_5: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_8: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_9: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_10: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut v_12: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_13: u64 = 0u64;
let mut v_14: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_15: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut r_16: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_1 = __f0.clone();
r_16 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_2 = __f0.clone();
r_16 = 1u8;
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_5 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_8 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_12 = __f0.clone();
v_13 = __f1.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_14 = __f0.clone();
r_16 = 0u8;
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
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

pub fn k_strata_storage_api_schedules_AutomationP_46c31a4a(mut a0: Tstrata_storage_api_schedules_AutomationPurged) -> u64 {
let mut t_0: u64 = 0u64;
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
t_0 = a0.f_0.clone();
t_1 = a0.f_1.clone();
t_2 = (t_0).wrapping_add(t_1);
if ((((t_2) < (t_0)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.AutomationPurged.total", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_3 = a0.f_2.clone();
t_4 = (t_2).wrapping_add(t_3);
if ((((t_4) < (t_2)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.AutomationPurged.total", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_5 = a0.f_3.clone();
t_6 = (t_4).wrapping_add(t_5);
if ((((t_6) < (t_4)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.AutomationPurged.total", &*(Arc::<str>::from("u64 overflow")));
} else {
}
return t_6;
}

pub fn k_strata_storage_api_schedules_DAY_MS_5ad42ae5(mut a0: u8) -> i64 {
return (86400000u64 as i64);
}

pub fn k_strata_storage_api_schedules_RUN_RETENTI_0d2a2421(mut a0: u8) -> i64 {
let mut t_0: i64 = 0i64;
t_0 = k_strata_storage_api_schedules_DAY_MS_5ad42ae5(0u8);
return ((90u64 as i64)).wrapping_mul(t_0);
}

pub fn k_strata_storage_api_schedules_Schedule_ha_2ea458eb(mut a0: Tstrata_storage_api_schedules_Schedule) -> u8 {
let mut t_0: u64 = 0u64;
let mut t_1: u64 = 0u64;
t_0 = a0.f_6.clone();
t_1 = a0.f_5.clone();
return (((t_0) < (t_1)) as u8);
}

pub fn k_strata_storage_api_schedules_apply_compl_fd9c626c(mut a0: Tstrata_storage_api_schedules_Schedule) -> Arc<dyn Fn(Tstrata_storage_api_schedules_ScheduleAdvance) -> Tstd_Tuple2_0a296f27> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_storage_api_schedules_ScheduleAdvance| -> Tstd_Tuple2_0a296f27 { k_strata_storage_api_schedules_apply_compl_fd9c626c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_schedules_ScheduleAdvance) -> Tstd_Tuple2_0a296f27>) };
}

pub fn k_strata_storage_api_schedules_apply_compl_fd9c626c_l_0(mut cp_1: Tstrata_storage_api_schedules_Schedule, mut a0: Tstrata_storage_api_schedules_ScheduleAdvance) -> Tstd_Tuple2_0a296f27 {
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_12: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_13: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_14: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut t_15: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_25: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_26: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_27: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut v_28: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_38: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_39: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_46: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_47: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut t_48: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut r_49: Tstd_Tuple2_0a296f27 = Tstd_Tuple2_0a296f27::__nm_zero();
let mut r_50: Tstd_Tuple2_0a296f27 = Tstd_Tuple2_0a296f27::__nm_zero();
t_2 = cp_1.f_3.clone();
if (t_2) != 0 {
t_3 = cp_1.f_0.clone();
t_4 = cp_1.f_1.clone();
t_5 = cp_1.f_2.clone();
t_6 = cp_1.f_3.clone();
t_7 = cp_1.f_4.clone();
t_8 = cp_1.f_5.clone();
t_9 = cp_1.f_6.clone();
t_10 = (t_9).wrapping_add(1u64);
if ((((t_10) < (t_9)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_11 = cp_1.f_7.clone();
t_12 = cp_1.f_8.clone();
t_13 = Tstrata_storage_api_schedules_Schedule { f_0: t_3, f_1: t_4, f_2: t_5, f_3: t_6, f_4: t_7, f_5: t_8, f_6: t_10, f_7: t_11, f_8: t_12 };
t_14 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) };
r_50 = Tstd_Tuple2_0a296f27 { f_0: t_13, f_1: t_14 };
} else {
t_15 = a0.f_1.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_16 = cp_1.f_0.clone();
t_17 = cp_1.f_1.clone();
t_18 = cp_1.f_2.clone();
t_19 = cp_1.f_3.clone();
t_20 = cp_1.f_4.clone();
t_21 = cp_1.f_5.clone();
t_22 = cp_1.f_6.clone();
t_23 = (t_22).wrapping_add(1u64);
if ((((t_23) < (t_22)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_24 = cp_1.f_7.clone();
t_25 = cp_1.f_8.clone();
t_26 = Tstrata_storage_api_schedules_Schedule { f_0: t_16, f_1: t_17, f_2: t_18, f_3: t_19, f_4: t_20, f_5: t_21, f_6: t_23, f_7: t_24, f_8: t_25 };
t_27 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) };
r_49 = Tstd_Tuple2_0a296f27 { f_0: t_26, f_1: t_27 };
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_28 = __f0.clone();
t_29 = cp_1.f_0.clone();
t_30 = cp_1.f_1.clone();
t_31 = cp_1.f_2.clone();
t_32 = cp_1.f_3.clone();
t_33 = cp_1.f_5.clone();
t_34 = (t_33).wrapping_add(1u64);
if ((((t_34) < (t_33)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_35 = cp_1.f_6.clone();
t_36 = (t_35).wrapping_add(1u64);
if ((((t_36) < (t_35)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_37 = cp_1.f_7.clone();
t_38 = cp_1.f_8.clone();
t_39 = Tstrata_storage_api_schedules_Schedule { f_0: t_29, f_1: t_30, f_2: t_31, f_3: t_32, f_4: v_28.clone(), f_5: t_34, f_6: t_36, f_7: t_37, f_8: t_38 };
t_40 = cp_1.f_0.clone();
t_41 = cp_1.f_5.clone();
t_42 = (t_41).wrapping_add(1u64);
if ((((t_42) < (t_41)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_43 = k_strata_storage_api_schedules_job_key_b6995867_u(t_40, t_42);
t_44 = cp_1.f_0.clone();
t_45 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C4(t_44, v_28.clone())) };
t_46 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
t_47 = Tstrata_storage_api_jobs_NewJob { f_0: t_43, f_1: t_45, f_2: v_28, f_3: t_46 };
t_48 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C1(t_47)) };
r_49 = Tstd_Tuple2_0a296f27 { f_0: t_39, f_1: t_48 };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
}
return r_50;
}

pub fn k_strata_storage_api_schedules_apply_compl_fd9c626c_u(mut a0: Tstrata_storage_api_schedules_Schedule, mut a1: Tstrata_storage_api_schedules_ScheduleAdvance) -> Tstd_Tuple2_0a296f27 {
let mut t_0: u8 = 0u8;
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_10: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_11: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_12: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut t_13: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_23: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_24: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_25: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut v_26: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_30: u8 = 0u8;
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_36: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_37: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_44: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_45: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut t_46: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut r_47: Tstd_Tuple2_0a296f27 = Tstd_Tuple2_0a296f27::__nm_zero();
let mut r_48: Tstd_Tuple2_0a296f27 = Tstd_Tuple2_0a296f27::__nm_zero();
t_0 = a0.f_3.clone();
if (t_0) != 0 {
t_1 = a0.f_0.clone();
t_2 = a0.f_1.clone();
t_3 = a0.f_2.clone();
t_4 = a0.f_3.clone();
t_5 = a0.f_4.clone();
t_6 = a0.f_5.clone();
t_7 = a0.f_6.clone();
t_8 = (t_7).wrapping_add(1u64);
if ((((t_8) < (t_7)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_9 = a0.f_7.clone();
t_10 = a0.f_8.clone();
t_11 = Tstrata_storage_api_schedules_Schedule { f_0: t_1, f_1: t_2, f_2: t_3, f_3: t_4, f_4: t_5, f_5: t_6, f_6: t_8, f_7: t_9, f_8: t_10 };
t_12 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) };
r_48 = Tstd_Tuple2_0a296f27 { f_0: t_11, f_1: t_12 };
} else {
t_13 = a1.f_1.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_14 = a0.f_0.clone();
t_15 = a0.f_1.clone();
t_16 = a0.f_2.clone();
t_17 = a0.f_3.clone();
t_18 = a0.f_4.clone();
t_19 = a0.f_5.clone();
t_20 = a0.f_6.clone();
t_21 = (t_20).wrapping_add(1u64);
if ((((t_21) < (t_20)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_22 = a0.f_7.clone();
t_23 = a0.f_8.clone();
t_24 = Tstrata_storage_api_schedules_Schedule { f_0: t_14, f_1: t_15, f_2: t_16, f_3: t_17, f_4: t_18, f_5: t_19, f_6: t_21, f_7: t_22, f_8: t_23 };
t_25 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) };
r_47 = Tstd_Tuple2_0a296f27 { f_0: t_24, f_1: t_25 };
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_26 = __f0.clone();
t_27 = a0.f_0.clone();
t_28 = a0.f_1.clone();
t_29 = a0.f_2.clone();
t_30 = a0.f_3.clone();
t_31 = a0.f_5.clone();
t_32 = (t_31).wrapping_add(1u64);
if ((((t_32) < (t_31)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_33 = a0.f_6.clone();
t_34 = (t_33).wrapping_add(1u64);
if ((((t_34) < (t_33)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_35 = a0.f_7.clone();
t_36 = a0.f_8.clone();
t_37 = Tstrata_storage_api_schedules_Schedule { f_0: t_27, f_1: t_28, f_2: t_29, f_3: t_30, f_4: v_26.clone(), f_5: t_32, f_6: t_34, f_7: t_35, f_8: t_36 };
t_38 = a0.f_0.clone();
t_39 = a0.f_5.clone();
t_40 = (t_39).wrapping_add(1u64);
if ((((t_40) < (t_39)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_completion", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_41 = k_strata_storage_api_schedules_job_key_b6995867_u(t_38, t_40);
t_42 = a0.f_0.clone();
t_43 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C4(t_42, v_26.clone())) };
t_44 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
t_45 = Tstrata_storage_api_jobs_NewJob { f_0: t_41, f_1: t_43, f_2: v_26, f_3: t_44 };
t_46 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C1(t_45)) };
r_47 = Tstd_Tuple2_0a296f27 { f_0: t_37, f_1: t_46 };
}
_ => {
__nm_trap();
}
}
}
r_48 = r_47;
}
return r_48;
}

pub fn k_strata_storage_api_schedules_apply_set_5b78727f(mut a0: Tstd_Option_5fc6fa5f) -> Arc<dyn Fn(Tstrata_storage_api_schedules_ScheduleSet) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_schedules_SetOutcome>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_storage_api_schedules_ScheduleSet| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_schedules_SetOutcome> { k_strata_storage_api_schedules_apply_set_5b78727f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_schedules_ScheduleSet) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_schedules_SetOutcome>>) };
}

pub fn k_strata_storage_api_schedules_apply_set_5b78727f_l_0(mut cp_95: Tstd_Option_5fc6fa5f, mut a0: Tstrata_storage_api_schedules_ScheduleSet) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_schedules_SetOutcome> {
return { let __c0 = a0; let __c1 = cp_95; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_storage_api_schedules_SetOutcome { k_strata_storage_api_schedules_apply_set_5b78727f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_schedules_SetOutcome>) };
}

pub fn k_strata_storage_api_schedules_apply_set_5b78727f_l_1(mut cp_2: Tstrata_storage_api_schedules_ScheduleSet, mut cp_3: Tstd_Option_5fc6fa5f, mut a0: Tstrata_types_Timestamp) -> Tstrata_storage_api_schedules_SetOutcome {
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_10: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_11: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut r_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut r_21: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_22: u8 = 0u8;
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut r_31: u64 = 0u64;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut r_36: u64 = 0u64;
let mut r_37: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut x_38: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut v_39: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Arc<str> = Arc::<str>::from("");
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut t_46: u8 = 0u8;
let mut r_47: u8 = 0u8;
let mut x_48: u8 = 0u8;
let mut t_49: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_50: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut v_51: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u64 = 0u64;
let mut t_55: u64 = 0u64;
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: u8 = 0u8;
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_62: u8 = 0u8;
let mut t_63: u64 = 0u64;
let mut t_64: u64 = 0u64;
let mut t_65: u64 = 0u64;
let mut t_66: u64 = 0u64;
let mut t_67: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_68: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_75: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_76: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut t_77: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_81: u8 = 0u8;
let mut t_82: u64 = 0u64;
let mut t_83: u64 = 0u64;
let mut t_84: u8 = 0u8;
let mut t_85: u8 = 0u8;
let mut r_86: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_87: u64 = 0u64;
let mut t_88: u64 = 0u64;
let mut t_89: u64 = 0u64;
let mut t_90: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_91: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_92: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut r_93: Tstrata_storage_api_schedules_SetOutcome = Tstrata_storage_api_schedules_SetOutcome::__nm_zero();
let mut r_94: Tstrata_storage_api_schedules_SetOutcome = Tstrata_storage_api_schedules_SetOutcome::__nm_zero();
{ let __nm_s = cp_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5fc6fa5f::C0 => {
t_4 = cp_2.f_0.clone();
t_5 = cp_2.f_1.clone();
t_6 = cp_2.f_3.clone();
t_7 = cp_2.f_2.clone();
t_8 = cp_2.f_4.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_10 = cp_2.f_3.clone();
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_9 = __f0.clone();
r_10 = v_9;
}
_ => {
__nm_trap();
}
}
}
r_37 = Tstrata_storage_api_schedules_Schedule { f_0: t_4, f_1: t_5, f_2: t_6, f_3: t_7, f_4: r_10, f_5: 0u64, f_6: 0u64, f_7: 0u64, f_8: a0 };
}
__nm_Tstd_Option_5fc6fa5f::C1(__f0) => {
v_11 = __f0.clone();
t_12 = v_11.f_1.clone();
t_13 = cp_2.f_1.clone();
t_14 = __nm_seq(&*(t_12), &*(t_13));
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
r_16 = cp_2.f_1.clone();
} else {
r_16 = v_11.f_1.clone();
}
t_17 = v_11.f_1.clone();
t_18 = cp_2.f_1.clone();
t_19 = __nm_seq(&*(t_17), &*(t_18));
t_20 = ((t_19) ^ (1u8));
if (t_20) != 0 {
r_21 = cp_2.f_3.clone();
} else {
r_21 = v_11.f_2.clone();
}
t_22 = cp_2.f_2.clone();
t_23 = v_11.f_1.clone();
t_24 = cp_2.f_1.clone();
t_25 = __nm_seq(&*(t_23), &*(t_24));
t_26 = ((t_25) ^ (1u8));
t_27 = v_11.f_6.clone();
t_28 = v_11.f_5.clone();
t_29 = (((t_27) < (t_28)) as u8);
t_30 = ((t_26) & (t_29));
if (t_30) != 0 {
r_31 = v_11.f_5.clone();
} else {
r_31 = v_11.f_6.clone();
}
t_32 = cp_2.f_2.clone();
t_33 = v_11.f_3.clone();
t_34 = ((t_33) ^ (1u8));
t_35 = ((t_32) & (t_34));
if (t_35) != 0 {
r_36 = v_11.f_5.clone();
} else {
r_36 = v_11.f_7.clone();
}
r_37 = Tstrata_storage_api_schedules_Schedule { f_1: r_16, f_2: r_21, f_3: t_22, f_6: r_31, f_7: r_36, f_8: a0, ..v_11 };
}
_ => {
__nm_trap();
}
}
}
x_38 = r_37;
{ let __nm_s = cp_3;
match &*__nm_s.v {
__nm_Tstd_Option_5fc6fa5f::C0 => {
r_47 = 0u8;
}
__nm_Tstd_Option_5fc6fa5f::C1(__f0) => {
v_39 = __f0.clone();
t_40 = v_39.f_1.clone();
t_41 = cp_2.f_1.clone();
t_42 = __nm_seq(&*(t_40), &*(t_41));
t_43 = ((t_42) ^ (1u8));
t_44 = v_39.f_6.clone();
t_45 = v_39.f_5.clone();
t_46 = (((t_44) < (t_45)) as u8);
r_47 = ((t_43) & (t_46));
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = cp_2.f_4.clone();
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_50 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) };
r_94 = Tstrata_storage_api_schedules_SetOutcome { f_0: x_38, f_1: t_50, f_2: x_48 };
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_51 = __f0.clone();
t_52 = x_38.f_3.clone();
t_53 = ((t_52) ^ (1u8));
t_54 = x_38.f_6.clone();
t_55 = x_38.f_5.clone();
t_56 = (((t_54) < (t_55)) as u8);
t_57 = ((t_56) ^ (1u8));
t_58 = ((t_53) & (t_57));
if (t_58) != 0 {
t_59 = x_38.f_0.clone();
t_60 = x_38.f_1.clone();
t_61 = x_38.f_2.clone();
t_62 = x_38.f_3.clone();
t_63 = x_38.f_5.clone();
t_64 = (t_63).wrapping_add(1u64);
if ((((t_64) < (t_63)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_set", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_65 = x_38.f_6.clone();
t_66 = x_38.f_7.clone();
t_67 = x_38.f_8.clone();
t_68 = Tstrata_storage_api_schedules_Schedule { f_0: t_59, f_1: t_60, f_2: t_61, f_3: t_62, f_4: v_51.clone(), f_5: t_64, f_6: t_65, f_7: t_66, f_8: t_67 };
t_69 = x_38.f_0.clone();
t_70 = x_38.f_5.clone();
t_71 = (t_70).wrapping_add(1u64);
if ((((t_71) < (t_70)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_set", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_72 = k_strata_storage_api_schedules_job_key_b6995867_u(t_69, t_71);
t_73 = x_38.f_0.clone();
t_74 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C4(t_73, v_51.clone())) };
t_75 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
t_76 = Tstrata_storage_api_jobs_NewJob { f_0: t_72, f_1: t_74, f_2: v_51, f_3: t_75 };
t_77 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C1(t_76)) };
r_93 = Tstrata_storage_api_schedules_SetOutcome { f_0: t_68, f_1: t_77, f_2: x_48 };
} else {
t_78 = x_38.f_0.clone();
t_79 = x_38.f_1.clone();
t_80 = x_38.f_2.clone();
t_81 = x_38.f_3.clone();
t_82 = x_38.f_6.clone();
t_83 = x_38.f_5.clone();
t_84 = (((t_82) < (t_83)) as u8);
t_85 = ((t_84) ^ (1u8));
if (t_85) != 0 {
r_86 = v_51;
} else {
r_86 = x_38.f_4.clone();
}
t_87 = x_38.f_5.clone();
t_88 = x_38.f_6.clone();
t_89 = x_38.f_7.clone();
t_90 = x_38.f_8.clone();
t_91 = Tstrata_storage_api_schedules_Schedule { f_0: t_78, f_1: t_79, f_2: t_80, f_3: t_81, f_4: r_86, f_5: t_87, f_6: t_88, f_7: t_89, f_8: t_90 };
t_92 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) };
r_93 = Tstrata_storage_api_schedules_SetOutcome { f_0: t_91, f_1: t_92, f_2: x_48 };
}
r_94 = r_93;
}
_ => {
__nm_trap();
}
}
}
return r_94;
}

pub fn k_strata_storage_api_schedules_apply_set_5b78727f_u(mut a0: Tstd_Option_5fc6fa5f, mut a1: Tstrata_storage_api_schedules_ScheduleSet, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_schedules_SetOutcome {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_3: u8 = 0u8;
let mut t_4: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_5: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_7: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut r_17: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut r_27: u64 = 0u64;
let mut t_28: u8 = 0u8;
let mut t_29: u8 = 0u8;
let mut t_30: u8 = 0u8;
let mut t_31: u8 = 0u8;
let mut r_32: u64 = 0u64;
let mut r_33: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut x_34: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut v_35: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u64 = 0u64;
let mut t_41: u64 = 0u64;
let mut t_42: u8 = 0u8;
let mut r_43: u8 = 0u8;
let mut x_44: u8 = 0u8;
let mut t_45: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_46: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut v_47: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: u64 = 0u64;
let mut t_51: u64 = 0u64;
let mut t_52: u8 = 0u8;
let mut t_53: u8 = 0u8;
let mut t_54: u8 = 0u8;
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: u64 = 0u64;
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_63: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_64: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: u64 = 0u64;
let mut t_67: u64 = 0u64;
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_71: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
let mut t_72: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut t_73: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_77: u8 = 0u8;
let mut t_78: u64 = 0u64;
let mut t_79: u64 = 0u64;
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut r_82: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_83: u64 = 0u64;
let mut t_84: u64 = 0u64;
let mut t_85: u64 = 0u64;
let mut t_86: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_87: Tstrata_storage_api_schedules_Schedule = Tstrata_storage_api_schedules_Schedule::__nm_zero();
let mut t_88: Tstd_Option_2583610b = Tstd_Option_2583610b::__nm_zero();
let mut r_89: Tstrata_storage_api_schedules_SetOutcome = Tstrata_storage_api_schedules_SetOutcome::__nm_zero();
let mut r_90: Tstrata_storage_api_schedules_SetOutcome = Tstrata_storage_api_schedules_SetOutcome::__nm_zero();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5fc6fa5f::C0 => {
t_0 = a1.f_0.clone();
t_1 = a1.f_1.clone();
t_2 = a1.f_3.clone();
t_3 = a1.f_2.clone();
t_4 = a1.f_4.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_6 = a1.f_3.clone();
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
r_33 = Tstrata_storage_api_schedules_Schedule { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: r_6, f_5: 0u64, f_6: 0u64, f_7: 0u64, f_8: a2 };
}
__nm_Tstd_Option_5fc6fa5f::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_1.clone();
t_9 = a1.f_1.clone();
t_10 = __nm_seq(&*(t_8), &*(t_9));
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
r_12 = a1.f_1.clone();
} else {
r_12 = v_7.f_1.clone();
}
t_13 = v_7.f_1.clone();
t_14 = a1.f_1.clone();
t_15 = __nm_seq(&*(t_13), &*(t_14));
t_16 = ((t_15) ^ (1u8));
if (t_16) != 0 {
r_17 = a1.f_3.clone();
} else {
r_17 = v_7.f_2.clone();
}
t_18 = a1.f_2.clone();
t_19 = v_7.f_1.clone();
t_20 = a1.f_1.clone();
t_21 = __nm_seq(&*(t_19), &*(t_20));
t_22 = ((t_21) ^ (1u8));
t_23 = v_7.f_6.clone();
t_24 = v_7.f_5.clone();
t_25 = (((t_23) < (t_24)) as u8);
t_26 = ((t_22) & (t_25));
if (t_26) != 0 {
r_27 = v_7.f_5.clone();
} else {
r_27 = v_7.f_6.clone();
}
t_28 = a1.f_2.clone();
t_29 = v_7.f_3.clone();
t_30 = ((t_29) ^ (1u8));
t_31 = ((t_28) & (t_30));
if (t_31) != 0 {
r_32 = v_7.f_5.clone();
} else {
r_32 = v_7.f_7.clone();
}
r_33 = Tstrata_storage_api_schedules_Schedule { f_1: r_12, f_2: r_17, f_3: t_18, f_6: r_27, f_7: r_32, f_8: a2, ..v_7 };
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_5fc6fa5f::C0 => {
r_43 = 0u8;
}
__nm_Tstd_Option_5fc6fa5f::C1(__f0) => {
v_35 = __f0.clone();
t_36 = v_35.f_1.clone();
t_37 = a1.f_1.clone();
t_38 = __nm_seq(&*(t_36), &*(t_37));
t_39 = ((t_38) ^ (1u8));
t_40 = v_35.f_6.clone();
t_41 = v_35.f_5.clone();
t_42 = (((t_40) < (t_41)) as u8);
r_43 = ((t_39) & (t_42));
}
_ => {
__nm_trap();
}
}
}
x_44 = r_43;
t_45 = a1.f_4.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_46 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) };
r_90 = Tstrata_storage_api_schedules_SetOutcome { f_0: x_34, f_1: t_46, f_2: x_44 };
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_47 = __f0.clone();
t_48 = x_34.f_3.clone();
t_49 = ((t_48) ^ (1u8));
t_50 = x_34.f_6.clone();
t_51 = x_34.f_5.clone();
t_52 = (((t_50) < (t_51)) as u8);
t_53 = ((t_52) ^ (1u8));
t_54 = ((t_49) & (t_53));
if (t_54) != 0 {
t_55 = x_34.f_0.clone();
t_56 = x_34.f_1.clone();
t_57 = x_34.f_2.clone();
t_58 = x_34.f_3.clone();
t_59 = x_34.f_5.clone();
t_60 = (t_59).wrapping_add(1u64);
if ((((t_60) < (t_59)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_set", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_61 = x_34.f_6.clone();
t_62 = x_34.f_7.clone();
t_63 = x_34.f_8.clone();
t_64 = Tstrata_storage_api_schedules_Schedule { f_0: t_55, f_1: t_56, f_2: t_57, f_3: t_58, f_4: v_47.clone(), f_5: t_60, f_6: t_61, f_7: t_62, f_8: t_63 };
t_65 = x_34.f_0.clone();
t_66 = x_34.f_5.clone();
t_67 = (t_66).wrapping_add(1u64);
if ((((t_67) < (t_66)) as u8)) != 0 {
__nm_fail("strata.storage_api.schedules.apply_set", &*(Arc::<str>::from("u64 overflow")));
} else {
}
t_68 = k_strata_storage_api_schedules_job_key_b6995867_u(t_65, t_67);
t_69 = x_34.f_0.clone();
t_70 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C4(t_69, v_47.clone())) };
t_71 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
t_72 = Tstrata_storage_api_jobs_NewJob { f_0: t_68, f_1: t_70, f_2: v_47, f_3: t_71 };
t_73 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C1(t_72)) };
r_89 = Tstrata_storage_api_schedules_SetOutcome { f_0: t_64, f_1: t_73, f_2: x_44 };
} else {
t_74 = x_34.f_0.clone();
t_75 = x_34.f_1.clone();
t_76 = x_34.f_2.clone();
t_77 = x_34.f_3.clone();
t_78 = x_34.f_6.clone();
t_79 = x_34.f_5.clone();
t_80 = (((t_78) < (t_79)) as u8);
t_81 = ((t_80) ^ (1u8));
if (t_81) != 0 {
r_82 = v_47;
} else {
r_82 = x_34.f_4.clone();
}
t_83 = x_34.f_5.clone();
t_84 = x_34.f_6.clone();
t_85 = x_34.f_7.clone();
t_86 = x_34.f_8.clone();
t_87 = Tstrata_storage_api_schedules_Schedule { f_0: t_74, f_1: t_75, f_2: t_76, f_3: t_77, f_4: r_82, f_5: t_83, f_6: t_84, f_7: t_85, f_8: t_86 };
t_88 = Tstd_Option_2583610b { v: Arc::new(__nm_Tstd_Option_2583610b::C0) };
r_89 = Tstrata_storage_api_schedules_SetOutcome { f_0: t_87, f_1: t_88, f_2: x_44 };
}
r_90 = r_89;
}
_ => {
__nm_trap();
}
}
}
return r_90;
}

pub fn k_strata_storage_api_schedules_job_key_b6995867(mut a0: Arc<str>) -> Arc<dyn Fn(u64) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Arc<str> { k_strata_storage_api_schedules_job_key_b6995867_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<str>>) };
}

pub fn k_strata_storage_api_schedules_job_key_b6995867_l_0(mut cp_1: Arc<str>, mut a0: u64) -> Arc<str> {
let mut t_2: Big = Big::default();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
t_2 = __nm_bofu(((a0) as u128));
t_3 = __nm_bdec(t_2);
t_4 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_3));
t_5 = __nm_cat(&*(cp_1), &*(t_4));
return __nm_cat(&*(Arc::<str>::from("schedule:")), &*(t_5));
}

pub fn k_strata_storage_api_schedules_job_key_b6995867_u(mut a0: Arc<str>, mut a1: u64) -> Arc<str> {
let mut t_0: Big = Big::default();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
t_0 = __nm_bofu(((a1) as u128));
t_1 = __nm_bdec(t_0);
t_2 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_1));
t_3 = __nm_cat(&*(a0), &*(t_2));
return __nm_cat(&*(Arc::<str>::from("schedule:")), &*(t_3));
}

pub fn k_strata_storage_api_schedules_new_schedul_b96f0cf5(mut a0: Arc<str>) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob>> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob> { k_strata_storage_api_schedules_new_schedul_b96f0cf5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob>>) };
}

pub fn k_strata_storage_api_schedules_new_schedul_b96f0cf5_l_0(mut cp_7: Arc<str>, mut a0: u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob> {
return { let __c0 = cp_7; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_storage_api_jobs_NewJob { k_strata_storage_api_schedules_new_schedul_b96f0cf5_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob>) };
}

pub fn k_strata_storage_api_schedules_new_schedul_b96f0cf5_l_1(mut cp_2: Arc<str>, mut cp_3: u64, mut a0: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_6: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
t_4 = k_strata_storage_api_schedules_job_key_b6995867_u(cp_2.clone(), cp_3);
t_5 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C4(cp_2, a0.clone())) };
t_6 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
return Tstrata_storage_api_jobs_NewJob { f_0: t_4, f_1: t_5, f_2: a0, f_3: t_6 };
}

pub fn k_strata_storage_api_schedules_new_schedul_b96f0cf5_u(mut a0: Arc<str>, mut a1: u64, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_2: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
t_0 = k_strata_storage_api_schedules_job_key_b6995867_u(a0.clone(), a1);
t_1 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C4(a0, a2.clone())) };
t_2 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
return Tstrata_storage_api_jobs_NewJob { f_0: t_0, f_1: t_1, f_2: a2, f_3: t_2 };
}

pub fn k_strata_storage_api_scope_CommitScope_key_9c58810c(mut a0: Tstrata_storage_api_scope_CommitScope) -> Tstd_Set_284063f7 {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut x_3: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Arc<str> = Arc::<str>::from("");
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = a0.f_1.clone();
t_2 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
x_3 = k_std_set_insert_9d1a40e7_u(t_0, t_1, t_2);
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_strata_storage_api_scope_EVERYTHING_08f9acee(0u8);
return k_std_set_insert_9d1a40e7_u(t_4, x_3, t_5);
}

pub fn k_strata_storage_api_scope_EVERYTHING_08f9acee(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("");
}

pub fn k_strata_storage_api_scope_HEADER_bfc7b0f6(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("#header");
}

pub fn k_strata_storage_api_scope_IDEMPOTENCY_BUC_60b7c7ba(mut a0: u8) -> u64 {
return 256u64;
}

pub fn k_strata_storage_api_scope_commit_written__a974304d(mut a0: Tstrata_storage_api_Commit) -> Tstd_Set_284063f7 {
let mut t_0: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut x_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Tstd_Option_1b8817ab = Tstd_Option_1b8817ab::__nm_zero();
let mut v_3: Tstrata_storage_api_IdempotencyEntry = Tstrata_storage_api_IdempotencyEntry::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut r_8: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = a0.f_0.clone();
x_1 = k_strata_storage_api_scope_written_keys_c2bb42ee(t_0);
t_2 = a0.f_4.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_1b8817ab::C0 => {
r_8 = x_1;
}
__nm_Tstd_Option_1b8817ab::C1(__f0) => {
v_3 = __f0.clone();
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = v_3.f_0.clone();
t_6 = v_3.f_1.clone();
t_7 = k_strata_storage_api_scope_idempotency_key_0824a7c6_u(t_5, t_6);
r_8 = k_std_set_insert_9d1a40e7_u(t_4, x_1, t_7);
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_storage_api_scope_conflict_4f6d1129(mut a0: Tstrata_storage_api_Commit) -> Arc<dyn Fn(Tstd_Option_41bef1c5) -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_StoreError>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_41bef1c5| -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_StoreError> { k_strata_storage_api_scope_conflict_4f6d1129_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_41bef1c5) -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_StoreError>>) };
}

pub fn k_strata_storage_api_scope_conflict_4f6d1129_l_0(mut cp_6: Tstrata_storage_api_Commit, mut a0: Tstd_Option_41bef1c5) -> Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_StoreError> {
return { let __c0 = cp_6; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_e0e5a386| -> Tstrata_storage_api_StoreError { k_strata_storage_api_scope_conflict_4f6d1129_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e0e5a386) -> Tstrata_storage_api_StoreError>) };
}

pub fn k_strata_storage_api_scope_conflict_4f6d1129_l_1(mut cp_2: Tstrata_storage_api_Commit, mut cp_5: Tstd_Option_41bef1c5, mut a0: Tstd_Option_e0e5a386) -> Tstrata_storage_api_StoreError {
let mut t_3: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_4: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
t_3 = cp_2.f_0.clone();
t_4 = t_3.f_1.clone();
return Tstrata_storage_api_StoreError { v: Arc::new(__nm_Tstrata_storage_api_StoreError::C0(t_4, cp_5, a0)) };
}

pub fn k_strata_storage_api_scope_conflict_4f6d1129_u(mut a0: Tstrata_storage_api_Commit, mut a1: Tstd_Option_41bef1c5, mut a2: Tstd_Option_e0e5a386) -> Tstrata_storage_api_StoreError {
let mut t_0: Tstrata_types_StateDelta = Tstrata_types_StateDelta::__nm_zero();
let mut t_1: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_1.clone();
return Tstrata_storage_api_StoreError { v: Arc::new(__nm_Tstrata_storage_api_StoreError::C0(t_1, a1, a2)) };
}

pub fn k_strata_storage_api_scope_conflicts_3637d806(mut a0: Tstd_Set_284063f7) -> Arc<dyn Fn(Tstd_Set_284063f7) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Set_284063f7| -> u8 { k_strata_storage_api_scope_conflicts_3637d806_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_284063f7) -> u8>) };
}

pub fn k_strata_storage_api_scope_conflicts_3637d806_l_0(mut cp_11: Tstd_Set_284063f7, mut a0: Tstd_Set_284063f7) -> u8 {
let mut t_10: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_10 = { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_storage_api_scope_conflicts_3637d806_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_12 = k_std_set_elements_d9bfcab4(cp_11);
return k_std_array_any_2cbde623_u(t_10, t_12);
}

pub fn k_strata_storage_api_scope_conflicts_3637d806_l_1(mut cp_8: Tstd_Set_284063f7, mut a0: Arc<str>) -> u8 {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u8 = 0u8;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_9: u8 = 0u8;
t_2 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
t_3 = __nm_seq(&*(a0.clone()), &*(t_2));
t_4 = k_strata_storage_api_scope_EVERYTHING_08f9acee(0u8);
t_5 = __nm_seq(&*(a0.clone()), &*(t_4));
t_6 = ((t_3) | (t_5));
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_9 = k_std_set_has_d3ea80de_u(t_7, cp_8, a0);
return ((t_6) | (t_9));
}

pub fn k_strata_storage_api_scope_conflicts_3637d806_u(mut a0: Tstd_Set_284063f7, mut a1: Tstd_Set_284063f7) -> u8 {
let mut t_9: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_9 = { let __c0 = a1; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_storage_api_scope_conflicts_3637d806_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_10 = k_std_set_elements_d9bfcab4(a0);
return k_std_array_any_2cbde623_u(t_9, t_10);
}

pub fn k_strata_storage_api_scope_conflicts_3637d806_u_l_0(mut cp_7: Tstd_Set_284063f7, mut a0: Arc<str>) -> u8 {
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_8: u8 = 0u8;
t_1 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
t_2 = __nm_seq(&*(a0.clone()), &*(t_1));
t_3 = k_strata_storage_api_scope_EVERYTHING_08f9acee(0u8);
t_4 = __nm_seq(&*(a0.clone()), &*(t_3));
t_5 = ((t_2) | (t_4));
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_8 = k_std_set_has_d3ea80de_u(t_6, cp_7, a0);
return ((t_5) | (t_8));
}

pub fn k_strata_storage_api_scope_idempotency_key_0824a7c6(mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_storage_api_scope_idempotency_key_0824a7c6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
}

pub fn k_strata_storage_api_scope_idempotency_key_0824a7c6_l_0(mut cp_1: Arc<str>, mut a0: Arc<str>) -> Arc<str> {
let mut t_2: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_8: u64 = 0u64;
let mut t_9: u8 = 0u8;
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut x_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_18: Big = Big::default();
let mut t_19: Arc<str> = Arc::<str>::from("");
t_2 = k_std_str_bytes_33c0a508(cp_1);
t_3 = Arc::new(Vec::<u8>::new());
t_4 = { let mut __t = t_3; let __v = 0u8; __nm_push("strata.storage_api.scope.idempotency_key", &mut __t, __v); __t };
t_5 = k_std_array_concat_83910b24_u(t_2, t_4);
t_6 = k_std_str_bytes_33c0a508(a0);
t_7 = k_std_array_concat_83910b24_u(t_5, t_6);
t_8 = 14695981039346656037u64;
t_10 = 0u64;
t_11 = (t_7.len() as u64);
'l_L_12: loop {
__nm_tick("strata.storage_api.scope.idempotency_key");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_7[__nm_ix(t_10)].clone();
t_13 = ((t_9) as u64);
t_14 = ((t_8) ^ (t_13));
t_8 = (t_14).wrapping_mul(1099511628211u64);
t_10 = (t_10).wrapping_add(1u64);
}
x_15 = t_8;
t_16 = k_strata_storage_api_scope_IDEMPOTENCY_BUC_60b7c7ba(0u8);
if ((((t_16) == (0u64)) as u8)) != 0 {
__nm_fail("strata.storage_api.scope.idempotency_key", &*(Arc::<str>::from("division by zero")));
} else {
}
t_17 = ((x_15) % (t_16));
t_18 = __nm_bofu(((t_17) as u128));
t_19 = __nm_bdec(t_18);
return __nm_cat(&*(Arc::<str>::from("#idempotency:")), &*(t_19));
}

pub fn k_strata_storage_api_scope_idempotency_key_0824a7c6_u(mut a0: Arc<str>, mut a1: Arc<str>) -> Arc<str> {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_6: u64 = 0u64;
let mut t_7: u8 = 0u8;
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut x_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_16: Big = Big::default();
let mut t_17: Arc<str> = Arc::<str>::from("");
t_0 = k_std_str_bytes_33c0a508(a0);
t_1 = Arc::new(Vec::<u8>::new());
t_2 = { let mut __t = t_1; let __v = 0u8; __nm_push("strata.storage_api.scope.idempotency_key", &mut __t, __v); __t };
t_3 = k_std_array_concat_83910b24_u(t_0, t_2);
t_4 = k_std_str_bytes_33c0a508(a1);
t_5 = k_std_array_concat_83910b24_u(t_3, t_4);
t_6 = 14695981039346656037u64;
t_8 = 0u64;
t_9 = (t_5.len() as u64);
'l_L_10: loop {
__nm_tick("strata.storage_api.scope.idempotency_key");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_5[__nm_ix(t_8)].clone();
t_11 = ((t_7) as u64);
t_12 = ((t_6) ^ (t_11));
t_6 = (t_12).wrapping_mul(1099511628211u64);
t_8 = (t_8).wrapping_add(1u64);
}
x_13 = t_6;
t_14 = k_strata_storage_api_scope_IDEMPOTENCY_BUC_60b7c7ba(0u8);
if ((((t_14) == (0u64)) as u8)) != 0 {
__nm_fail("strata.storage_api.scope.idempotency_key", &*(Arc::<str>::from("division by zero")));
} else {
}
t_15 = ((x_13) % (t_14));
t_16 = __nm_bofu(((t_15) as u128));
t_17 = __nm_bdec(t_16);
return __nm_cat(&*(Arc::<str>::from("#idempotency:")), &*(t_17));
}

pub fn k_strata_storage_api_scope_summary_key_27643e36(mut a0: Arc<str>) -> Arc<str> {
return __nm_cat(&*(Arc::<str>::from("#summary:")), &*(a0));
}

pub fn k_strata_storage_api_scope_type_key_ff7ee517(mut a0: Tstrata_types_ObjectTypeId) -> Arc<str> {
return a0.f_0.clone();
}

pub fn k_strata_storage_api_scope_written_keys_c2bb42ee(mut a0: Tstrata_types_StateDelta) -> Tstd_Set_284063f7 {
let mut t_0: Arc<Vec<Tstrata_types_DeltaOp>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_3: Tstrata_types_DeltaOp = Tstrata_types_DeltaOp::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_12: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_16: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut v_17: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_18: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_21: u64 = 0u64;
let mut v_22: Tstrata_types_LedgerDelta = Tstrata_types_LedgerDelta::__nm_zero();
let mut v_23: Tstrata_types_SummaryDelta = Tstrata_types_SummaryDelta::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_5.clone();
t_1 = k_std_set_empty_f00da84b();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.storage_api.scope.written_keys");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_DeltaOp::C0(__f0) => {
v_8 = __f0.clone();
r_25 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
}
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
v_9 = __f0.clone();
r_25 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
}
__nm_Tstrata_types_DeltaOp::C2(__f0, __f1) => {
v_10 = __f0.clone();
v_11 = __f1.clone();
r_25 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
}
__nm_Tstrata_types_DeltaOp::C3(__f0) => {
v_12 = __f0.clone();
t_13 = v_12.f_1.clone();
r_25 = k_strata_storage_api_scope_type_key_ff7ee517(t_13);
}
__nm_Tstrata_types_DeltaOp::C4(__f0, __f1) => {
v_14 = __f0.clone();
v_15 = __f1.clone();
r_25 = k_strata_storage_api_scope_type_key_ff7ee517(v_14);
}
__nm_Tstrata_types_DeltaOp::C5(__f0) => {
v_16 = __f0.clone();
r_25 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
}
__nm_Tstrata_types_DeltaOp::C6(__f0, __f1, __f2) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
v_19 = __f2.clone();
r_25 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
}
__nm_Tstrata_types_DeltaOp::C7(__f0, __f1) => {
v_20 = __f0.clone();
v_21 = __f1.clone();
r_25 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
}
__nm_Tstrata_types_DeltaOp::C8(__f0) => {
v_22 = __f0.clone();
r_25 = k_strata_storage_api_scope_HEADER_bfc7b0f6(0u8);
}
__nm_Tstrata_types_DeltaOp::C9(__f0) => {
v_23 = __f0.clone();
t_24 = v_23.f_0.clone();
r_25 = k_strata_storage_api_scope_summary_key_27643e36(t_24);
}
_ => {
__nm_trap();
}
}
}
t_2 = k_std_set_insert_9d1a40e7_u(t_7, t_2, r_25);
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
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

pub fn k_strata_storage_api_sealed_blind_matches_c0f4458f_u(mut a0: Arc<str>, mut a1: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: u8 = 0u8;
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: u64 = 0u64;
let mut x_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut v_15: Tstrata_storage_api_sealed_Token = Tstrata_storage_api_sealed_Token::__nm_zero();
let mut x_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut v_22: i64 = 0i64;
let mut v_23: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_24: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_25: u8 = 0u8;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_25 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_25 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_25 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(0u8);
t_4 = k_std_str_starts_with_27c40306_u(v_2.clone(), t_3);
if (t_4) != 0 {
t_5 = k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(0u8);
t_6 = __nm_bofu(((__nm_sblen(&*(t_5))) as u128));
t_7 = __nm_bofu(((__nm_sblen(&*(v_2.clone()))) as u128));
t_8 = k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(0u8);
t_9 = __nm_bofu(((__nm_sblen(&*(t_8))) as u128));
t_10 = __nm_bsub(t_7, t_9);
t_11 = __nm_bofu(((__nm_sblen(&*(v_2.clone()))) as u128));
if (((__nm_blt(t_6.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), Big::S(0i64))) | (((__nm_blt(t_11.clone(), t_6.clone())) | (__nm_blt(__nm_bsub(t_11.clone(), t_6.clone()), t_10.clone())))))))) != 0 {
__nm_fail("strata.storage_api.sealed.blind_matches", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_12 = (((__nm_btos(t_6.clone())) as u64)).wrapping_add(((__nm_btos(t_10.clone())) as u64));
if ((((((__nm_sbound(&*(v_2.clone()), ((__nm_btos(t_6.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(v_2.clone()), t_12)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.storage_api.sealed.blind_matches", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_13 = __nm_sslice(&*(v_2), ((__nm_btos(t_6)) as u64), ((__nm_btos(t_10)) as u64));
t_14 = k_strata_storage_api_sealed_parse_token_ca831549(a0);
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_5a6bc32e::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_5a6bc32e::C1(__f0) => {
v_15 = __f0.clone();
x_16 = k_strata_storage_api_sealed_Token_blind_ha_dbee29ce(v_15);
t_19 = { let __c0 = x_13; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_storage_api_sealed_blind_matches_c0f4458f_u_l_17(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
r_20 = k_std_array_any_2cbde623_u(t_19, x_16);
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
} else {
r_21 = 0u8;
}
r_25 = r_21;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_22 = __f0.clone();
r_25 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_23 = __f0.clone();
r_25 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_24 = __f0.clone();
r_25 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_25;
}

pub fn k_strata_storage_api_sealed_blind_matches_c0f4458f_u_l_17(mut cp_18: Arc<str>, mut a0: Arc<str>) -> u8 {
return __nm_seq(&*(a0), &*(cp_18));
}

pub fn k_strata_storage_api_sealed_blind_value_de578cf7(mut a0: Arc<str>) -> Tstrata_types_Value {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(0u8);
t_1 = __nm_cat(&*(t_0), &*(a0));
return Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_1)) };
}

pub fn k_strata_storage_api_sealed_format_token_7f0b63ac(mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<str>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Arc<str>> { k_strata_storage_api_sealed_format_token_7f0b63ac_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<str>>>) };
}

pub fn k_strata_storage_api_sealed_format_token_7f0b63ac_l_0(mut cp_9: Arc<str>, mut a0: Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Arc<str>> {
return { let __c0 = cp_9; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_storage_api_sealed_format_token_7f0b63ac_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
}

pub fn k_strata_storage_api_sealed_format_token_7f0b63ac_l_1(mut cp_3: Arc<str>, mut cp_4: Arc<str>, mut a0: Arc<str>) -> Arc<str> {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
t_2 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_5 = __nm_cat(&*(Arc::<str>::from(":")), &*(a0));
t_6 = __nm_cat(&*(cp_4), &*(t_5));
t_7 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_6));
t_8 = __nm_cat(&*(cp_3), &*(t_7));
return __nm_cat(&*(t_2), &*(t_8));
}

pub fn k_strata_storage_api_sealed_format_token_7f0b63ac_u(mut a0: Arc<str>, mut a1: Arc<str>, mut a2: Arc<str>) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_storage_api_sealed_TOKEN_PREFIX_d56e2a1c(0u8);
t_1 = __nm_cat(&*(Arc::<str>::from(":")), &*(a2));
t_2 = __nm_cat(&*(a1), &*(t_1));
t_3 = __nm_cat(&*(Arc::<str>::from(":")), &*(t_2));
t_4 = __nm_cat(&*(a0), &*(t_3));
return __nm_cat(&*(t_0), &*(t_4));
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

pub fn k_strata_storage_api_sealed_is_blind_d25cc678(mut a0: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut v_4: i64 = 0i64;
let mut v_5: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_7: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_storage_api_sealed_BLIND_PREFIX_bc001665(0u8);
r_7 = k_std_str_starts_with_27c40306_u(v_2, t_3);
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_4 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_5 = __f0.clone();
r_7 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_6 = __f0.clone();
r_7 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_storage_api_sealed_is_sealed_eea74843(mut a0: Tstrata_types_Value) -> u8 {
let mut v_0: u8 = 0u8;
let mut v_1: i64 = 0i64;
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstd_Option_5a6bc32e = Tstd_Option_5a6bc32e::__nm_zero();
let mut v_4: Tstrata_storage_api_sealed_Token = Tstrata_storage_api_sealed_Token::__nm_zero();
let mut r_5: u8 = 0u8;
let mut v_6: i64 = 0i64;
let mut v_7: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_8: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_9: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_9 = 0u8;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_0 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_1 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_2 = __f0.clone();
t_3 = k_strata_storage_api_sealed_parse_token_ca831549(v_2);
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_5a6bc32e::C0 => {
r_5 = 0u8;
}
__nm_Tstd_Option_5a6bc32e::C1(__f0) => {
v_4 = __f0.clone();
r_5 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_9 = r_5;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_6 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_7 = __f0.clone();
r_9 = 0u8;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_8 = __f0.clone();
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_9;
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

pub fn k_strata_storage_api_segment_jobs_batch_jo_54e48517(mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob> { k_strata_storage_api_segment_jobs_batch_jo_54e48517_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob>>) };
}

pub fn k_strata_storage_api_segment_jobs_batch_jo_54e48517_l_0(mut cp_13: Tstrata_kernel_segments_Batch, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_storage_api_jobs_NewJob { k_strata_storage_api_segment_jobs_batch_jo_54e48517_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob>) };
}

pub fn k_strata_storage_api_segment_jobs_batch_jo_54e48517_l_1(mut cp_2: Tstrata_kernel_segments_Batch, mut cp_3: Arc<str>, mut a0: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_6: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u64 = 0u64;
let mut t_9: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_10: Tstrata_storage_api_segment_jobs_SegmentWork = Tstrata_storage_api_segment_jobs_SegmentWork::__nm_zero();
let mut t_11: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_12: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
t_4 = k_strata_storage_api_segment_jobs_batch_ke_7e494f92_u(cp_2.clone(), cp_3);
t_5 = cp_2.f_0.clone();
t_6 = cp_2.f_1.clone();
t_7 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_6);
t_8 = cp_2.f_2.clone();
t_9 = cp_2.f_3.clone();
t_10 = Tstrata_storage_api_segment_jobs_SegmentWork { v: Arc::new(__nm_Tstrata_storage_api_segment_jobs_SegmentWork::C0(t_5, t_7, t_8, t_9)) };
t_11 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C3(t_10)) };
t_12 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
return Tstrata_storage_api_jobs_NewJob { f_0: t_4, f_1: t_11, f_2: a0, f_3: t_12 };
}

pub fn k_strata_storage_api_segment_jobs_batch_jo_54e48517_u(mut a0: Tstrata_kernel_segments_Batch, mut a1: Arc<str>, mut a2: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_2: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: u64 = 0u64;
let mut t_5: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_6: Tstrata_storage_api_segment_jobs_SegmentWork = Tstrata_storage_api_segment_jobs_SegmentWork::__nm_zero();
let mut t_7: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_8: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
t_0 = k_strata_storage_api_segment_jobs_batch_ke_7e494f92_u(a0.clone(), a1);
t_1 = a0.f_0.clone();
t_2 = a0.f_1.clone();
t_3 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_2);
t_4 = a0.f_2.clone();
t_5 = a0.f_3.clone();
t_6 = Tstrata_storage_api_segment_jobs_SegmentWork { v: Arc::new(__nm_Tstrata_storage_api_segment_jobs_SegmentWork::C0(t_1, t_3, t_4, t_5)) };
t_7 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C3(t_6)) };
t_8 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
return Tstrata_storage_api_jobs_NewJob { f_0: t_0, f_1: t_7, f_2: a2, f_3: t_8 };
}

pub fn k_strata_storage_api_segment_jobs_batch_ke_7e494f92(mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<str>) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<str> { k_strata_storage_api_segment_jobs_batch_ke_7e494f92_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<str>>) };
}

pub fn k_strata_storage_api_segment_jobs_batch_ke_7e494f92_l_0(mut cp_1: Tstrata_kernel_segments_Batch, mut a0: Arc<str>) -> Arc<str> {
let mut t_2: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_3: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u64 = 0u64;
let mut t_12: Big = Big::default();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_17: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_18: u64 = 0u64;
let mut t_19: Big = Big::default();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
t_2 = cp_1.f_0.clone();
t_3 = t_2.f_0.clone();
t_4 = t_3.f_0.clone();
t_5 = __nm_cat(&*(Arc::<str>::from("segb:")), &*(t_4));
t_6 = __nm_cat(&*(t_5), &*(Arc::<str>::from(":")));
t_7 = cp_1.f_1.clone();
t_8 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_7);
t_9 = __nm_cat(&*(t_6), &*(t_8));
t_10 = __nm_cat(&*(t_9), &*(Arc::<str>::from(":")));
t_11 = cp_1.f_2.clone();
t_12 = __nm_bofu(((t_11) as u128));
t_13 = __nm_bdec(t_12);
t_14 = __nm_cat(&*(t_10), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(":")));
t_16 = cp_1.f_3.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_18 = 0u64;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_17 = __f0.clone();
r_18 = v_17.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
t_19 = __nm_bofu(((r_18) as u128));
t_20 = __nm_bdec(t_19);
t_21 = __nm_cat(&*(t_15), &*(t_20));
t_22 = __nm_cat(&*(t_21), &*(Arc::<str>::from(":")));
t_23 = k_strata_storage_api_segment_jobs_short_218a92be(a0);
return __nm_cat(&*(t_22), &*(t_23));
}

pub fn k_strata_storage_api_segment_jobs_batch_ke_7e494f92_u(mut a0: Tstrata_kernel_segments_Batch, mut a1: Arc<str>) -> Arc<str> {
let mut t_0: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_1: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u64 = 0u64;
let mut t_10: Big = Big::default();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_15: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_16: u64 = 0u64;
let mut t_17: Big = Big::default();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
t_0 = a0.f_0.clone();
t_1 = t_0.f_0.clone();
t_2 = t_1.f_0.clone();
t_3 = __nm_cat(&*(Arc::<str>::from("segb:")), &*(t_2));
t_4 = __nm_cat(&*(t_3), &*(Arc::<str>::from(":")));
t_5 = a0.f_1.clone();
t_6 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_5);
t_7 = __nm_cat(&*(t_4), &*(t_6));
t_8 = __nm_cat(&*(t_7), &*(Arc::<str>::from(":")));
t_9 = a0.f_2.clone();
t_10 = __nm_bofu(((t_9) as u128));
t_11 = __nm_bdec(t_10);
t_12 = __nm_cat(&*(t_8), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(":")));
t_14 = a0.f_3.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_9c2dd50d::C0 => {
r_16 = 0u64;
}
__nm_Tstd_Option_9c2dd50d::C1(__f0) => {
v_15 = __f0.clone();
r_16 = v_15.f_0.clone();
}
_ => {
__nm_trap();
}
}
}
t_17 = __nm_bofu(((r_16) as u128));
t_18 = __nm_bdec(t_17);
t_19 = __nm_cat(&*(t_13), &*(t_18));
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(":")));
t_21 = k_strata_storage_api_segment_jobs_short_218a92be(a1);
return __nm_cat(&*(t_20), &*(t_21));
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

pub fn k_strata_storage_api_segment_jobs_events_j_8c86b8a5(mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_storage_api_jobs_NewJob { k_strata_storage_api_segment_jobs_events_j_8c86b8a5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob>) };
}

pub fn k_strata_storage_api_segment_jobs_events_j_8c86b8a5_l_0(mut cp_1: Arc<str>, mut a0: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_storage_api_segment_jobs_SegmentWork = Tstrata_storage_api_segment_jobs_SegmentWork::__nm_zero();
let mut t_5: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_6: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
t_2 = k_strata_storage_api_segment_jobs_short_218a92be(cp_1);
t_3 = __nm_cat(&*(Arc::<str>::from("sege:")), &*(t_2));
t_4 = Tstrata_storage_api_segment_jobs_SegmentWork { v: Arc::new(__nm_Tstrata_storage_api_segment_jobs_SegmentWork::C2) };
t_5 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C3(t_4)) };
t_6 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
return Tstrata_storage_api_jobs_NewJob { f_0: t_3, f_1: t_5, f_2: a0, f_3: t_6 };
}

pub fn k_strata_storage_api_segment_jobs_events_j_8c86b8a5_u(mut a0: Arc<str>, mut a1: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Tstrata_storage_api_segment_jobs_SegmentWork = Tstrata_storage_api_segment_jobs_SegmentWork::__nm_zero();
let mut t_3: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_4: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
t_0 = k_strata_storage_api_segment_jobs_short_218a92be(a0);
t_1 = __nm_cat(&*(Arc::<str>::from("sege:")), &*(t_0));
t_2 = Tstrata_storage_api_segment_jobs_SegmentWork { v: Arc::new(__nm_Tstrata_storage_api_segment_jobs_SegmentWork::C2) };
t_3 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C3(t_2)) };
t_4 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
return Tstrata_storage_api_jobs_NewJob { f_0: t_1, f_1: t_3, f_2: a1, f_3: t_4 };
}

pub fn k_strata_storage_api_segment_jobs_interval_15c393ab(mut a0: Tstrata_kernel_segments_Segment) -> Tstd_Option_960e8fd3 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut v_2: u32 = 0u32;
let mut t_3: u8 = 0u8;
let mut t_4: i64 = 0i64;
let mut t_5: i64 = 0i64;
let mut r_6: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_7: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut r_8: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
t_0 = a0.f_5.clone();
if (t_0) != 0 {
t_1 = a0.f_7.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
r_7 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_2 = __f0.clone();
t_3 = (((v_2) > (0u32)) as u8);
if (t_3) != 0 {
t_4 = ((v_2) as i64);
t_5 = (t_4).wrapping_mul((1000u64 as i64));
r_6 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_5)) };
} else {
r_6 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
r_7 = r_6;
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
} else {
r_8 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) };
}
return r_8;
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

pub fn k_strata_storage_api_segment_jobs_next_ref_eef21de9(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_b2614e51> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_b2614e51 { k_strata_storage_api_segment_jobs_next_ref_eef21de9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_b2614e51>) };
}

pub fn k_strata_storage_api_segment_jobs_next_ref_eef21de9_l_0(mut cp_1: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_b2614e51 {
let mut t_2: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_3: i64 = 0i64;
let mut t_4: i64 = 0i64;
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
let mut t_11: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_12: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
t_2 = k_strata_storage_api_segment_jobs_interval_15c393ab(cp_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_12 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_3 = __f0.clone();
t_4 = a0.f_0.clone();
t_5 = __nm_bofs(((t_4) as i128));
t_6 = __nm_bofs(((v_3) as i128));
t_7 = k_std_int_div_euclid_e279a2e8_u(t_5, t_6);
if (((__nm_blt(t_7.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_7.clone())))) != 0 {
__nm_fail("strata.storage_api.segment_jobs.next_refresh", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_8 = ((__nm_btos(t_7)) as i64);
t_9 = (t_8).wrapping_add((1u64 as i64));
t_10 = (t_9).wrapping_mul(v_3);
t_11 = Tstrata_types_Timestamp { f_0: t_10 };
r_12 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_storage_api_segment_jobs_next_ref_eef21de9_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_Timestamp) -> Tstd_Option_b2614e51 {
let mut t_0: Tstd_Option_960e8fd3 = Tstd_Option_960e8fd3::__nm_zero();
let mut v_1: i64 = 0i64;
let mut t_2: i64 = 0i64;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut r_10: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
t_0 = k_strata_storage_api_segment_jobs_interval_15c393ab(a0);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_960e8fd3::C0 => {
r_10 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a1.f_0.clone();
t_3 = __nm_bofs(((t_2) as i128));
t_4 = __nm_bofs(((v_1) as i128));
t_5 = k_std_int_div_euclid_e279a2e8_u(t_3, t_4);
if (((__nm_blt(t_5.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), t_5.clone())))) != 0 {
__nm_fail("strata.storage_api.segment_jobs.next_refresh", &*(Arc::<str>::from("i64 out of range")));
} else {
}
t_6 = ((__nm_btos(t_5)) as i64);
t_7 = (t_6).wrapping_add((1u64 as i64));
t_8 = (t_7).wrapping_mul(v_1);
t_9 = Tstrata_types_Timestamp { f_0: t_8 };
r_10 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_9)) };
}
_ => {
__nm_trap();
}
}
}
return r_10;
}

pub fn k_strata_storage_api_segment_jobs_of_write_2606143f(mut a0: Tstrata_kernel_segments_SegmentWrite) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_storage_api_jobs_NewJob>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_storage_api_jobs_NewJob>>> { k_strata_storage_api_segment_jobs_of_write_2606143f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_storage_api_jobs_NewJob>>>>) };
}

pub fn k_strata_storage_api_segment_jobs_of_write_2606143f_l_0(mut cp_35: Tstrata_kernel_segments_SegmentWrite, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_storage_api_jobs_NewJob>>> {
return { let __c0 = cp_35; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<Vec<Tstrata_storage_api_jobs_NewJob>> { k_strata_storage_api_segment_jobs_of_write_2606143f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_storage_api_jobs_NewJob>>>) };
}

pub fn k_strata_storage_api_segment_jobs_of_write_2606143f_l_1(mut cp_2: Tstrata_kernel_segments_SegmentWrite, mut cp_11: Arc<str>, mut a0: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_storage_api_jobs_NewJob>> {
let mut t_3: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_6: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_12: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut v_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_19: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_24: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_25: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_26: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut r_27: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut t_32: u8 = 0u8;
let mut t_33: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut r_34: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
t_3 = cp_2.f_8.clone();
t_4 = Arc::new(Vec::<Tstrata_storage_api_jobs_NewJob>::new());
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.storage_api.segment_jobs.of_write");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchChange::C0(__f0) => {
v_10 = __f0.clone();
t_12 = k_strata_storage_api_segment_jobs_batch_jo_54e48517_u(v_10, cp_11.clone(), a0.clone());
r_15 = { let mut __t = t_5; let __v = t_12; __nm_push("strata.storage_api.segment_jobs.of_write", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_segments_BatchChange::C1(__f0, __f1) => {
v_13 = __f0.clone();
v_14 = __f1.clone();
r_15 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_15;
t_7 = (t_7).wrapping_add(1u64);
}
x_16 = t_5;
t_17 = cp_2.f_3.clone();
t_18 = x_16;
t_20 = 0u64;
t_21 = (t_17.len() as u64);
'l_L_22: loop {
__nm_tick("strata.storage_api.segment_jobs.of_write");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_17[__nm_ix(t_20)].clone();
t_23 = k_strata_storage_api_segment_jobs_next_ref_eef21de9_u(t_19.clone(), a0.clone());
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_27 = t_18;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_24 = __f0.clone();
t_25 = t_19.f_0.clone();
t_26 = k_strata_storage_api_segment_jobs_refresh__b1d78b14_u(t_25, v_24);
r_27 = { let mut __t = t_18; let __v = t_26; __nm_push("strata.storage_api.segment_jobs.of_write", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_18 = r_27;
t_20 = (t_20).wrapping_add(1u64);
}
x_28 = t_18;
t_29 = Big::S(0i64);
t_30 = cp_2.f_2.clone();
t_31 = __nm_bofu((((t_30.len() as u64)) as u128));
t_32 = __nm_blt(t_29, t_31);
if (t_32) != 0 {
t_33 = k_strata_storage_api_segment_jobs_events_j_8c86b8a5_u(cp_11, a0);
r_34 = { let mut __t = x_28; let __v = t_33; __nm_push("strata.storage_api.segment_jobs.of_write", &mut __t, __v); __t };
} else {
r_34 = x_28;
}
return r_34;
}

pub fn k_strata_storage_api_segment_jobs_of_write_2606143f_u(mut a0: Tstrata_kernel_segments_SegmentWrite, mut a1: Arc<str>, mut a2: Tstrata_types_Timestamp) -> Arc<Vec<Tstrata_storage_api_jobs_NewJob>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_3: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_8: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut v_9: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_15: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_19: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_20: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_22: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut r_23: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut x_24: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
let mut t_25: Big = Big::default();
let mut t_26: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_27: Big = Big::default();
let mut t_28: u8 = 0u8;
let mut t_29: Tstrata_storage_api_jobs_NewJob = Tstrata_storage_api_jobs_NewJob::__nm_zero();
let mut r_30: Arc<Vec<Tstrata_storage_api_jobs_NewJob>> = Arc::new(Vec::new());
t_0 = a0.f_8.clone();
t_1 = Arc::new(Vec::<Tstrata_storage_api_jobs_NewJob>::new());
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.storage_api.segment_jobs.of_write");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchChange::C0(__f0) => {
v_7 = __f0.clone();
t_8 = k_strata_storage_api_segment_jobs_batch_jo_54e48517_u(v_7, a1.clone(), a2.clone());
r_11 = { let mut __t = t_2; let __v = t_8; __nm_push("strata.storage_api.segment_jobs.of_write", &mut __t, __v); __t };
}
__nm_Tstrata_kernel_segments_BatchChange::C1(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_11 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_11;
t_4 = (t_4).wrapping_add(1u64);
}
x_12 = t_2;
t_13 = a0.f_3.clone();
t_14 = x_12;
t_16 = 0u64;
t_17 = (t_13.len() as u64);
'l_L_18: loop {
__nm_tick("strata.storage_api.segment_jobs.of_write");
if ((((t_16) >= (t_17)) as u8)) != 0 {
break 'l_L_18;
} else {
}
t_15 = t_13[__nm_ix(t_16)].clone();
t_19 = k_strata_storage_api_segment_jobs_next_ref_eef21de9_u(t_15.clone(), a2.clone());
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_23 = t_14;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_20 = __f0.clone();
t_21 = t_15.f_0.clone();
t_22 = k_strata_storage_api_segment_jobs_refresh__b1d78b14_u(t_21, v_20);
r_23 = { let mut __t = t_14; let __v = t_22; __nm_push("strata.storage_api.segment_jobs.of_write", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_14 = r_23;
t_16 = (t_16).wrapping_add(1u64);
}
x_24 = t_14;
t_25 = Big::S(0i64);
t_26 = a0.f_2.clone();
t_27 = __nm_bofu((((t_26.len() as u64)) as u128));
t_28 = __nm_blt(t_25, t_27);
if (t_28) != 0 {
t_29 = k_strata_storage_api_segment_jobs_events_j_8c86b8a5_u(a1, a2);
r_30 = { let mut __t = x_24; let __v = t_29; __nm_push("strata.storage_api.segment_jobs.of_write", &mut __t, __v); __t };
} else {
r_30 = x_24;
}
return r_30;
}

pub fn k_strata_storage_api_segment_jobs_refresh__b1d78b14(mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_storage_api_jobs_NewJob { k_strata_storage_api_segment_jobs_refresh__b1d78b14_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob>) };
}

pub fn k_strata_storage_api_segment_jobs_refresh__b1d78b14_l_0(mut cp_1: Tstrata_types_SegmentId, mut a0: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
let mut t_2: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: i64 = 0i64;
let mut t_7: Big = Big::default();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_storage_api_segment_jobs_SegmentWork = Tstrata_storage_api_segment_jobs_SegmentWork::__nm_zero();
let mut t_11: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_12: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = t_2.f_0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from("segr:")), &*(t_3));
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(":")));
t_6 = a0.f_0.clone();
t_7 = __nm_bofs(((t_6) as i128));
t_8 = __nm_bdec(t_7);
t_9 = __nm_cat(&*(t_5), &*(t_8));
t_10 = Tstrata_storage_api_segment_jobs_SegmentWork { v: Arc::new(__nm_Tstrata_storage_api_segment_jobs_SegmentWork::C1(cp_1, a0.clone())) };
t_11 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C3(t_10)) };
t_12 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
return Tstrata_storage_api_jobs_NewJob { f_0: t_9, f_1: t_11, f_2: a0, f_3: t_12 };
}

pub fn k_strata_storage_api_segment_jobs_refresh__b1d78b14_u(mut a0: Tstrata_types_SegmentId, mut a1: Tstrata_types_Timestamp) -> Tstrata_storage_api_jobs_NewJob {
let mut t_0: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: i64 = 0i64;
let mut t_5: Big = Big::default();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_storage_api_segment_jobs_SegmentWork = Tstrata_storage_api_segment_jobs_SegmentWork::__nm_zero();
let mut t_9: Tstrata_storage_api_jobs_JobWork = Tstrata_storage_api_jobs_JobWork::__nm_zero();
let mut t_10: Tstrata_storage_api_jobs_RetryPolicy = Tstrata_storage_api_jobs_RetryPolicy::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_0.clone();
t_2 = __nm_cat(&*(Arc::<str>::from("segr:")), &*(t_1));
t_3 = __nm_cat(&*(t_2), &*(Arc::<str>::from(":")));
t_4 = a1.f_0.clone();
t_5 = __nm_bofs(((t_4) as i128));
t_6 = __nm_bdec(t_5);
t_7 = __nm_cat(&*(t_3), &*(t_6));
t_8 = Tstrata_storage_api_segment_jobs_SegmentWork { v: Arc::new(__nm_Tstrata_storage_api_segment_jobs_SegmentWork::C1(a0, a1.clone())) };
t_9 = Tstrata_storage_api_jobs_JobWork { v: Arc::new(__nm_Tstrata_storage_api_jobs_JobWork::C3(t_8)) };
t_10 = k_strata_storage_api_jobs_RetryPolicy_defa_c52cd4e2(0u8);
return Tstrata_storage_api_jobs_NewJob { f_0: t_7, f_1: t_9, f_2: a1, f_3: t_10 };
}

pub fn k_strata_storage_api_segment_jobs_short_218a92be(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Big = Big::default();
t_0 = k_std_str_bytes_33c0a508(a0);
t_1 = k_strata_kernel_canon_hash_bytes_fa5251c7(t_0);
t_2 = Big::S(16i64);
return k_std_str_prefix_chars_8554a0ae_u(t_1, t_2);
}

pub fn k_strata_storage_api_segments_write_confli_d1681dd4(mut a0: u8) -> Tstrata_storage_api_StoreError {
let mut t_0: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_1: Tstd_Option_41bef1c5 = Tstd_Option_41bef1c5::__nm_zero();
let mut t_2: Tstd_Option_e0e5a386 = Tstd_Option_e0e5a386::__nm_zero();
t_0 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) };
t_1 = Tstd_Option_41bef1c5 { v: Arc::new(__nm_Tstd_Option_41bef1c5::C0) };
t_2 = Tstd_Option_e0e5a386 { v: Arc::new(__nm_Tstd_Option_e0e5a386::C0) };
return Tstrata_storage_api_StoreError { v: Arc::new(__nm_Tstrata_storage_api_StoreError::C0(t_0, t_1, t_2)) };
}

pub fn k_strata_storage_api_throttle_refund_d8df7d51(mut a0: Tstrata_storage_api_ThrottleRow) -> Arc<dyn Fn(u32) -> Tstrata_storage_api_ThrottleRow> {
return { let __c0 = a0; (Arc::new(move |_a0: u32| -> Tstrata_storage_api_ThrottleRow { k_strata_storage_api_throttle_refund_d8df7d51_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u32) -> Tstrata_storage_api_ThrottleRow>) };
}

pub fn k_strata_storage_api_throttle_refund_d8df7d51_l_0(mut cp_1: Tstrata_storage_api_ThrottleRow, mut a0: u32) -> Tstrata_storage_api_ThrottleRow {
let mut t_2: u32 = 0u32;
let mut t_3: u8 = 0u8;
let mut t_4: u32 = 0u32;
let mut t_5: u32 = 0u32;
let mut r_6: u32 = 0u32;
let mut x_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut r_9: i64 = 0i64;
let mut x_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
t_2 = cp_1.f_0.clone();
t_3 = (((t_2) == (0u32)) as u8);
if (t_3) != 0 {
r_6 = 0u32;
} else {
t_4 = cp_1.f_0.clone();
t_5 = (t_4).wrapping_sub(1u32);
if ((((1u32) > (t_4)) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_refund", &*(Arc::<str>::from("u32 overflow")));
} else {
}
r_6 = t_5;
}
x_7 = r_6;
t_8 = (((x_7) < (a0)) as u8);
if (t_8) != 0 {
r_9 = (0u64 as i64);
} else {
r_9 = cp_1.f_2.clone();
}
x_10 = r_9;
t_11 = cp_1.f_1.clone();
t_12 = cp_1.f_3.clone();
return Tstrata_storage_api_ThrottleRow { f_0: x_7, f_1: t_11, f_2: x_10, f_3: t_12 };
}

pub fn k_strata_storage_api_throttle_refund_d8df7d51_u(mut a0: Tstrata_storage_api_ThrottleRow, mut a1: u32) -> Tstrata_storage_api_ThrottleRow {
let mut t_0: u32 = 0u32;
let mut t_1: u8 = 0u8;
let mut t_2: u32 = 0u32;
let mut t_3: u32 = 0u32;
let mut r_4: u32 = 0u32;
let mut x_5: u32 = 0u32;
let mut t_6: u8 = 0u8;
let mut r_7: i64 = 0i64;
let mut x_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: i64 = 0i64;
t_0 = a0.f_0.clone();
t_1 = (((t_0) == (0u32)) as u8);
if (t_1) != 0 {
r_4 = 0u32;
} else {
t_2 = a0.f_0.clone();
t_3 = (t_2).wrapping_sub(1u32);
if ((((1u32) > (t_2)) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_refund", &*(Arc::<str>::from("u32 overflow")));
} else {
}
r_4 = t_3;
}
x_5 = r_4;
t_6 = (((x_5) < (a1)) as u8);
if (t_6) != 0 {
r_7 = (0u64 as i64);
} else {
r_7 = a0.f_2.clone();
}
x_8 = r_7;
t_9 = a0.f_1.clone();
t_10 = a0.f_3.clone();
return Tstrata_storage_api_ThrottleRow { f_0: x_5, f_1: t_9, f_2: x_8, f_3: t_10 };
}

pub fn k_strata_storage_api_throttle_step_e906042c(mut a0: Tstd_Option_ff6573ca) -> Arc<dyn Fn(Tstrata_storage_api_ThrottleRule) -> Arc<dyn Fn(i64) -> Tstrata_types_Result_cc42cb09>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_storage_api_ThrottleRule| -> Arc<dyn Fn(i64) -> Tstrata_types_Result_cc42cb09> { k_strata_storage_api_throttle_step_e906042c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_storage_api_ThrottleRule) -> Arc<dyn Fn(i64) -> Tstrata_types_Result_cc42cb09>>) };
}

pub fn k_strata_storage_api_throttle_step_e906042c_l_0(mut cp_47: Tstd_Option_ff6573ca, mut a0: Tstrata_storage_api_ThrottleRule) -> Arc<dyn Fn(i64) -> Tstrata_types_Result_cc42cb09> {
return { let __c0 = a0; let __c1 = cp_47; (Arc::new(move |_a0: i64| -> Tstrata_types_Result_cc42cb09 { k_strata_storage_api_throttle_step_e906042c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(i64) -> Tstrata_types_Result_cc42cb09>) };
}

pub fn k_strata_storage_api_throttle_step_e906042c_l_1(mut cp_2: Tstrata_storage_api_ThrottleRule, mut cp_4: Tstd_Option_ff6573ca, mut a0: i64) -> Tstrata_types_Result_cc42cb09 {
let mut x_3: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut v_5: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut r_6: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut x_7: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut t_8: i64 = 0i64;
let mut t_9: u8 = 0u8;
let mut t_10: i64 = 0i64;
let mut t_11: i64 = 0i64;
let mut t_12: i64 = 0i64;
let mut t_13: i64 = 0i64;
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: i64 = 0i64;
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: i64 = 0i64;
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut r_22: u8 = 0u8;
let mut r_23: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut x_24: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut t_25: u32 = 0u32;
let mut t_26: u8 = 0u8;
let mut t_27: u32 = 0u32;
let mut t_28: u32 = 0u32;
let mut r_29: u32 = 0u32;
let mut x_30: u32 = 0u32;
let mut t_31: u32 = 0u32;
let mut t_32: u8 = 0u8;
let mut t_33: i64 = 0i64;
let mut t_34: i64 = 0i64;
let mut r_35: i64 = 0i64;
let mut x_36: i64 = 0i64;
let mut t_37: i64 = 0i64;
let mut t_38: i64 = 0i64;
let mut t_39: i64 = 0i64;
let mut x_40: i64 = 0i64;
let mut t_41: u8 = 0u8;
let mut r_42: i64 = 0i64;
let mut x_43: i64 = 0i64;
let mut t_44: i64 = 0i64;
let mut t_45: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut r_46: Tstrata_types_Result_cc42cb09 = Tstrata_types_Result_cc42cb09::__nm_zero();
x_3 = Tstrata_storage_api_ThrottleRow { f_0: 0u32, f_1: a0, f_2: (0u64 as i64), f_3: (0u64 as i64) };
{ let __nm_s = cp_4;
match &*__nm_s.v {
__nm_Tstd_Option_ff6573ca::C0 => {
r_6 = x_3;
}
__nm_Tstd_Option_ff6573ca::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
t_8 = x_7.f_2.clone();
t_9 = (((t_8) > (a0)) as u8);
if (t_9) != 0 {
t_10 = x_7.f_2.clone();
r_46 = Tstrata_types_Result_cc42cb09 { v: Arc::new(__nm_Tstrata_types_Result_cc42cb09::C1(t_10)) };
} else {
t_11 = x_7.f_1.clone();
t_12 = (a0).wrapping_sub(t_11);
if ((((((((a0) ^ (t_11))) & (((a0) ^ (t_12))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_step", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_13 = cp_2.f_2.clone();
t_14 = (((t_12) >= (t_13)) as u8);
if (t_14) != 0 {
r_22 = 1u8;
} else {
t_15 = cp_2.f_4.clone();
t_16 = x_7.f_2.clone();
t_17 = (((t_16) == ((0u64 as i64))) as u8);
t_18 = ((t_17) ^ (1u8));
t_19 = x_7.f_2.clone();
t_20 = (((a0) >= (t_19)) as u8);
t_21 = ((t_18) & (t_20));
r_22 = ((t_15) & (t_21));
}
if (r_22) != 0 {
r_23 = Tstrata_storage_api_ThrottleRow { f_0: 0u32, f_1: a0, f_2: (0u64 as i64), f_3: (0u64 as i64) };
} else {
r_23 = x_7;
}
x_24 = r_23;
t_25 = x_24.f_0.clone();
t_26 = (((t_25) == (4294967295u32)) as u8);
if (t_26) != 0 {
r_29 = x_24.f_0.clone();
} else {
t_27 = x_24.f_0.clone();
t_28 = (t_27).wrapping_add(1u32);
if ((((t_28) < (t_27)) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_step", &*(Arc::<str>::from("u32 overflow")));
} else {
}
r_29 = t_28;
}
x_30 = r_29;
t_31 = cp_2.f_1.clone();
t_32 = (((x_30) >= (t_31)) as u8);
if (t_32) != 0 {
t_33 = cp_2.f_3.clone();
t_34 = (a0).wrapping_add(t_33);
if ((((((((a0) ^ (t_34))) & (((t_33) ^ (t_34))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_step", &*(Arc::<str>::from("i64 overflow")));
} else {
}
r_35 = t_34;
} else {
r_35 = x_24.f_2.clone();
}
x_36 = r_35;
t_37 = x_24.f_1.clone();
t_38 = cp_2.f_2.clone();
t_39 = (t_37).wrapping_add(t_38);
if ((((((((t_37) ^ (t_39))) & (((t_38) ^ (t_39))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_step", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_40 = t_39;
t_41 = (((x_40) > (x_36)) as u8);
if (t_41) != 0 {
r_42 = x_40;
} else {
r_42 = x_36;
}
x_43 = r_42;
t_44 = x_24.f_1.clone();
t_45 = Tstrata_storage_api_ThrottleRow { f_0: x_30, f_1: t_44, f_2: x_36, f_3: x_43 };
r_46 = Tstrata_types_Result_cc42cb09 { v: Arc::new(__nm_Tstrata_types_Result_cc42cb09::C0(t_45)) };
}
return r_46;
}

pub fn k_strata_storage_api_throttle_step_e906042c_u(mut a0: Tstd_Option_ff6573ca, mut a1: Tstrata_storage_api_ThrottleRule, mut a2: i64) -> Tstrata_types_Result_cc42cb09 {
let mut x_0: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut v_1: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut r_2: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut x_3: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut t_4: i64 = 0i64;
let mut t_5: u8 = 0u8;
let mut t_6: i64 = 0i64;
let mut t_7: i64 = 0i64;
let mut t_8: i64 = 0i64;
let mut t_9: i64 = 0i64;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: i64 = 0i64;
let mut t_13: u8 = 0u8;
let mut t_14: u8 = 0u8;
let mut t_15: i64 = 0i64;
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
let mut r_19: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut x_20: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut t_21: u32 = 0u32;
let mut t_22: u8 = 0u8;
let mut t_23: u32 = 0u32;
let mut t_24: u32 = 0u32;
let mut r_25: u32 = 0u32;
let mut x_26: u32 = 0u32;
let mut t_27: u32 = 0u32;
let mut t_28: u8 = 0u8;
let mut t_29: i64 = 0i64;
let mut t_30: i64 = 0i64;
let mut r_31: i64 = 0i64;
let mut x_32: i64 = 0i64;
let mut t_33: i64 = 0i64;
let mut t_34: i64 = 0i64;
let mut t_35: i64 = 0i64;
let mut x_36: i64 = 0i64;
let mut t_37: u8 = 0u8;
let mut r_38: i64 = 0i64;
let mut x_39: i64 = 0i64;
let mut t_40: i64 = 0i64;
let mut t_41: Tstrata_storage_api_ThrottleRow = Tstrata_storage_api_ThrottleRow::__nm_zero();
let mut r_42: Tstrata_types_Result_cc42cb09 = Tstrata_types_Result_cc42cb09::__nm_zero();
x_0 = Tstrata_storage_api_ThrottleRow { f_0: 0u32, f_1: a2, f_2: (0u64 as i64), f_3: (0u64 as i64) };
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstd_Option_ff6573ca::C0 => {
r_2 = x_0;
}
__nm_Tstd_Option_ff6573ca::C1(__f0) => {
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
t_4 = x_3.f_2.clone();
t_5 = (((t_4) > (a2)) as u8);
if (t_5) != 0 {
t_6 = x_3.f_2.clone();
r_42 = Tstrata_types_Result_cc42cb09 { v: Arc::new(__nm_Tstrata_types_Result_cc42cb09::C1(t_6)) };
} else {
t_7 = x_3.f_1.clone();
t_8 = (a2).wrapping_sub(t_7);
if ((((((((a2) ^ (t_7))) & (((a2) ^ (t_8))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_step", &*(Arc::<str>::from("i64 overflow")));
} else {
}
t_9 = a1.f_2.clone();
t_10 = (((t_8) >= (t_9)) as u8);
if (t_10) != 0 {
r_18 = 1u8;
} else {
t_11 = a1.f_4.clone();
t_12 = x_3.f_2.clone();
t_13 = (((t_12) == ((0u64 as i64))) as u8);
t_14 = ((t_13) ^ (1u8));
t_15 = x_3.f_2.clone();
t_16 = (((a2) >= (t_15)) as u8);
t_17 = ((t_14) & (t_16));
r_18 = ((t_11) & (t_17));
}
if (r_18) != 0 {
r_19 = Tstrata_storage_api_ThrottleRow { f_0: 0u32, f_1: a2, f_2: (0u64 as i64), f_3: (0u64 as i64) };
} else {
r_19 = x_3;
}
x_20 = r_19;
t_21 = x_20.f_0.clone();
t_22 = (((t_21) == (4294967295u32)) as u8);
if (t_22) != 0 {
r_25 = x_20.f_0.clone();
} else {
t_23 = x_20.f_0.clone();
t_24 = (t_23).wrapping_add(1u32);
if ((((t_24) < (t_23)) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_step", &*(Arc::<str>::from("u32 overflow")));
} else {
}
r_25 = t_24;
}
x_26 = r_25;
t_27 = a1.f_1.clone();
t_28 = (((x_26) >= (t_27)) as u8);
if (t_28) != 0 {
t_29 = a1.f_3.clone();
t_30 = (a2).wrapping_add(t_29);
if ((((((((a2) ^ (t_30))) & (((t_29) ^ (t_30))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_step", &*(Arc::<str>::from("i64 overflow")));
} else {
}
r_31 = t_30;
} else {
r_31 = x_20.f_2.clone();
}
x_32 = r_31;
t_33 = x_20.f_1.clone();
t_34 = a1.f_2.clone();
t_35 = (t_33).wrapping_add(t_34);
if ((((((((t_33) ^ (t_35))) & (((t_34) ^ (t_35))))) < ((0u64 as i64))) as u8)) != 0 {
__nm_fail("strata.storage_api.throttle_step", &*(Arc::<str>::from("i64 overflow")));
} else {
}
x_36 = t_35;
t_37 = (((x_36) > (x_32)) as u8);
if (t_37) != 0 {
r_38 = x_36;
} else {
r_38 = x_32;
}
x_39 = r_38;
t_40 = x_20.f_1.clone();
t_41 = Tstrata_storage_api_ThrottleRow { f_0: x_26, f_1: t_40, f_2: x_32, f_3: x_39 };
r_42 = Tstrata_types_Result_cc42cb09 { v: Arc::new(__nm_Tstrata_types_Result_cc42cb09::C0(t_41)) };
}
return r_42;
}

pub fn k_strata_storage_api_valid_idempotency_key_8c511f26(mut a0: Arc<str>) -> u8 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: u8 = 0u8;
let mut t_8: Arc<dyn Fn(u8) -> u8> = (Arc::new(|_p0: u8| -> u8 { __nm_trap() }) as Arc<dyn Fn(u8) -> u8>);
let mut t_9: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
x_0 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_blt(t_1, x_0.clone());
t_3 = k_strata_storage_api_MAX_IDEMPOTENCY_KEY_L_148d031f(0u8);
t_4 = __nm_ble(x_0, t_3);
t_8 = { (Arc::new(move |_a0: u8| -> u8 { k_strata_storage_api_valid_idempotency_key_8c511f26_l_5(_a0) }) as Arc<dyn Fn(u8) -> u8>) };
t_9 = k_std_str_bytes_33c0a508(a0);
t_10 = k_std_array_all_2c953a97_u(t_8, t_9);
t_11 = ((t_4) & (t_10));
return ((t_2) & (t_11));
}

pub fn k_strata_storage_api_valid_idempotency_key_8c511f26_l_5(mut a0: u8) -> u8 {
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
t_6 = (((a0) >= (33u8)) as u8);
t_7 = (((a0) <= (126u8)) as u8);
return ((t_6) & (t_7));
}

pub fn k_strata_storage_api_writer_FENCED_6bdeae30(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("the tenant is now written by another writer; nothing was committed, send the request again");
}

pub fn k_strata_storage_api_writer_expired_d9d1dbe0(mut a0: u8) -> Tstrata_storage_api_ExecuteError {
let mut t_0: Tstrata_storage_api_StoreError = Tstrata_storage_api_StoreError::__nm_zero();
t_0 = Tstrata_storage_api_StoreError { v: Arc::new(__nm_Tstrata_storage_api_StoreError::C3(Arc::<str>::from("the request's deadline passed before the change was committed; nothing was committed"))) };
return Tstrata_storage_api_ExecuteError { v: Arc::new(__nm_Tstrata_storage_api_ExecuteError::C1(t_0)) };
}

pub fn k_strata_storage_api_writer_fenced_error_d7b46ad5(mut a0: u8) -> Tstrata_storage_api_ExecuteError {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: Tstrata_storage_api_StoreError = Tstrata_storage_api_StoreError::__nm_zero();
t_0 = k_strata_storage_api_writer_FENCED_6bdeae30(0u8);
t_1 = Tstrata_storage_api_StoreError { v: Arc::new(__nm_Tstrata_storage_api_StoreError::C3(t_0)) };
return Tstrata_storage_api_ExecuteError { v: Arc::new(__nm_Tstrata_storage_api_ExecuteError::C1(t_1)) };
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

pub fn k_strata_storage_api_writer_outcome_unknow_ae9e0301(mut a0: u8) -> Tstrata_storage_api_ExecuteError {
let mut t_0: Tstrata_storage_api_StoreError = Tstrata_storage_api_StoreError::__nm_zero();
t_0 = Tstrata_storage_api_StoreError { v: Arc::new(__nm_Tstrata_storage_api_StoreError::C4(Arc::<str>::from("the store failed while writing this change and could not be read back; it may or may not have been committed (send it again with the same idempotency key)"))) };
return Tstrata_storage_api_ExecuteError { v: Arc::new(__nm_Tstrata_storage_api_ExecuteError::C1(t_0)) };
}

